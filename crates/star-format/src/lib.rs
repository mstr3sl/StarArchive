#![forbid(unsafe_code)]
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use star_crypto::{Cipher, Credentials};
use std::io::{Read, Seek, SeekFrom, Write};
pub const INDEX_MAX: u64 = 192 * 1024 * 1024;
pub const COUNT: usize = 1_500_000;
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct Entry {
    pub path: String,
    pub dir: bool,
    pub size: u64,
    pub mtime: i64,
    pub mode: u32,
    #[serde(skip_deserializing, default)]
    pub packed: u64,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Index {
    #[serde(deserialize_with = "bounded")]
    pub entries: Vec<Entry>,
    #[serde(deserialize_with = "bounded")]
    pub blocks: Vec<(u8, u32, u32)>,
}

fn bounded<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    struct Items<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Items<T> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("bounded index array")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
            let mut out = Vec::new();
            while let Some(v) = seq.next_element()? {
                if out.len() >= COUNT {
                    return Err(serde::de::Error::custom("Too many entries or blocks"));
                }
                if out.len() == out.capacity() {
                    out.try_reserve_exact(4096)
                        .map_err(serde::de::Error::custom)?;
                }
                out.push(v);
            }
            Ok(out)
        }
    }
    d.deserialize_seq(Items(std::marker::PhantomData))
}
impl Index {
    pub fn write(&self, c: &Cipher, w: &mut impl Write) -> Result<()> {
        let mut data = serde_json::to_vec(self)?;
        c.process(u64::MAX, &mut data, true)?;
        ensure!(data.len() as u64 <= INDEX_MAX, "Index exceeds 192 MiB");
        w.write_all(&data)?;
        w.write_all(&(data.len() as u64).to_le_bytes())?;
        Ok(())
    }
    pub fn read(r: &mut (impl Read + Seek), cred: &Credentials) -> Result<(Self, Cipher, u64)> {
        let mut h = [0; 100];
        r.read_exact(&mut h)?;

        let end = r.seek(SeekFrom::End(-8))?;
        let mut len = [0; 8];
        r.read_exact(&mut len)?;
        let len = u64::from_le_bytes(len);
        ensure!(len <= INDEX_MAX && len + 100 <= end, "Invalid index length");
        r.seek(SeekFrom::Start(end - len))?;
        let c = Cipher::open(h, cred)?;
        let mut data = vec![0; len as usize];
        r.read_exact(&mut data)?;
        c.process(u64::MAX, &mut data, false)?;
        let mut idx: Self = serde_json::from_slice(&data)?;
        ensure!(
            idx.entries.len() <= COUNT && idx.blocks.len() <= COUNT,
            "Too many entries or blocks"
        );
        let mut raw = 0u64;
        let mut pos = 100u64;
        for &(id, n, m) in &idx.blocks {
            ensure!(
                id <= 4
                    && (1..=1048576).contains(&n)
                    && m > c.overhead() as u32
                    && m <= n + c.overhead() as u32,
                "Invalid block descriptor"
            );
            raw += n as u64;
            pos += m as u64;
        }
        ensure!(pos == end - len, "Data length mismatch");
        let (mut i, mut used) = (0, 0u64);
        for e in &mut idx.entries {
            ensure!(
                e.size <= raw && (!e.dir || e.size == 0),
                "Invalid entry size"
            );
            raw -= e.size;
            let mut left = e.size;
            while left != 0 {
                let (_, n, m) = idx.blocks[i];
                let take = left.min(n as u64 - used);
                e.packed += ((used + take) * m as u64 / n as u64) - (used * m as u64 / n as u64);
                used += take;
                left -= take;
                if used == n as u64 {
                    i += 1;
                    used = 0;
                }
            }
        }
        ensure!(raw == 0, "Unreferenced data");
        Ok((idx, c, end + 8))
    }
}
