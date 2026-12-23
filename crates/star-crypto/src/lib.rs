#![forbid(unsafe_code)]
use aes_gcm::Aes256Gcm;
use anyhow::{anyhow, ensure, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{AeadInPlace, KeyInit},
    XChaCha20Poly1305,
};
use rand::{rngs::OsRng, RngCore};
use std::{fs::File, io::Read, path::PathBuf};
use zeroize::Zeroizing;

pub const MAGIC: &[u8; 8] = b"STAR\r\n\x1a\xa7";
pub type Header = [u8; 100];
type Key = Zeroizing<[u8; 32]>;
#[derive(Default)]
pub struct Credentials {
    pub password: Zeroizing<String>,
    pub keyfile: Option<PathBuf>,
}
impl Credentials {
    pub fn present(&self) -> bool {
        !self.password.is_empty() || self.keyfile.is_some()
    }
}
pub struct Cipher {
    pub header: Header,
    key: Key,
}
fn derive(h: &Header, c: &Credentials) -> Result<Key> {
    let mem = u32::from_le_bytes(h[12..16].try_into()?);
    let passes = u32::from_le_bytes(h[16..20].try_into()?);
    ensure!(
        (64..=512).contains(&mem) && (3..=8).contains(&passes),
        "Unsafe Argon2 parameters"
    );
    ensure!(c.present(), "Password or keyfile required");
    ensure!(
        c.keyfile.is_some() == (h[10] & 2 != 0),
        "Keyfile setting does not match archive"
    );
    let mut input = Zeroizing::new(c.password.as_bytes().to_vec());
    if let Some(path) = &c.keyfile {
        let mut file = File::open(path)?;
        ensure!(
            (1..=64 * 1024 * 1024).contains(&file.metadata()?.len()),
            "Keyfile must be 1 byte to 64 MiB"
        );
        let mut bytes = Zeroizing::new(Vec::new());
        file.by_ref()
            .take(64 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            (1..=64 * 1024 * 1024).contains(&bytes.len()),
            "Invalid keyfile"
        );
        input.extend_from_slice(blake3::hash(&bytes).as_bytes());
    }
    let mut out = Key::default();
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(mem * 1024, passes, 1, Some(32)).map_err(|_| anyhow!("Argon2 parameters"))?,
    )
    .hash_password_into(&input, &h[20..36], out.as_mut())
    .map_err(|_| anyhow!("Key derivation failed"))?;
    Ok(out)
}
fn crypt(
    h: &Header,
    key: &Key,
    id: u64,
    aad: &[u8],
    data: &mut Vec<u8>,
    encrypt: bool,
) -> Result<()> {
    let mut nonce = [0; 24];
    nonce[..16].copy_from_slice(&h[36..52]);
    nonce[16..].copy_from_slice(&id.to_le_bytes());
    macro_rules! run {
        ($ty:ty,$nonce:expr) => {{
            let a = <$ty>::new((&**key).into());
            if encrypt {
                a.encrypt_in_place($nonce.into(), aad, data)
            } else {
                a.decrypt_in_place($nonce.into(), aad, data)
            }
        }};
    }
    if h[9] == 1 {
        run!(XChaCha20Poly1305, &nonce[..])
    } else {
        run!(Aes256Gcm, &nonce[12..])
    }
    .map_err(|_| anyhow!("Authentication failed. Check password, keyfile and archive integrity."))
}
impl Cipher {
    pub fn create(
        c: &Credentials,
        algorithm: u8,
        private: bool,
        mib: u32,
        passes: u32,
    ) -> Result<Self> {
        let mut h = [0; 100];
        h[..8].copy_from_slice(MAGIC);
        h[8] = 1;
        let mut key = Key::default();
        if c.present() {
            ensure!(matches!(algorithm, 1 | 2), "Unknown cipher");
            h[9] = algorithm;
            h[10] = private as u8 + 2 * c.keyfile.is_some() as u8;
            h[12..16].copy_from_slice(&mib.to_le_bytes());
            h[16..20].copy_from_slice(&passes.to_le_bytes());
            OsRng.try_fill_bytes(&mut h[20..52])?;
            OsRng.try_fill_bytes(key.as_mut())?;
            let mut buf = Zeroizing::new(key.to_vec());
            crypt(&h, &derive(&h, c)?, 0, &h[..52], &mut buf, true)?;
            h[52..].copy_from_slice(&buf);
        }
        Ok(Self { header: h, key })
    }
    pub fn open(h: Header, c: &Credentials) -> Result<Self> {
        ensure!(
            &h[..8] == MAGIC && h[8] == 1 && h[9] <= 2 && h[10] <= 3 && h[11] == 0,
            "Invalid or unsupported STAR header"
        );
        let mut key = Key::default();
        if h[9] != 0 {
            let mut buf = Zeroizing::new(h[52..].to_vec());
            crypt(&h, &derive(&h, c)?, 0, &h[..52], &mut buf, false)?;
            key.copy_from_slice(&buf);
        } else {
            ensure!(
                h[10..].iter().all(|b| *b == 0) && !c.present(),
                "Expected a plain archive without credentials"
            );
        }
        Ok(Self { header: h, key })
    }
    pub fn overhead(&self) -> usize {
        if self.header[9] == 0 {
            32
        } else {
            16
        }
    }
    pub fn process(&self, id: u64, buf: &mut Vec<u8>, write: bool) -> Result<()> {
        ensure!(id > 0, "Invalid frame number");
        let h = &self.header;
        if !write {
            ensure!(buf.len() >= self.overhead(), "Truncated frame")
        }
        if h[9] == 0 {
            let mut hash = blake3::Hasher::new();
            hash.update(h);
            hash.update(&id.to_le_bytes());
            let len = buf.len() - if write { 0 } else { 32 };
            hash.update(&buf[..len]);
            if write {
                buf.extend_from_slice(hash.finalize().as_bytes())
            } else {
                ensure!(
                    hash.finalize().as_bytes() == &buf[len..],
                    "Checksum mismatch"
                );
                buf.truncate(len)
            }
        } else if id == u64::MAX && h[10] & 1 == 0 {
            let mut tag = if write {
                vec![]
            } else {
                buf.split_off(buf.len() - 16)
            };
            let mut aad = h.to_vec();
            aad.extend_from_slice(buf);
            crypt(h, &self.key, id, &aad, &mut tag, write)?;
            buf.extend(tag);
        } else {
            crypt(h, &self.key, id, h, buf, write)?
        }
        Ok(())
    }
}
