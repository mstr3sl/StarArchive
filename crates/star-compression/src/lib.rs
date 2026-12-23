#![forbid(unsafe_code)]
use anyhow::{bail, ensure, Result};
use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use lzma_rust2::{Lzma2Options, Lzma2Reader, Lzma2Writer};
use std::io::{Read, Write};
pub const BLOCK: usize = 1024 * 1024;
pub fn choose(algo: &str, preset: &str, name: &str) -> Result<u8> {
    if preset == "store" || algo == "store" {
        return Ok(0);
    }
    Ok(match algo {
        "auto" => {
            let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            if [
                "zip", "star", "gz", "xz", "zst", "rar", "7z", "mp3", "mp4", "mov", "webp", "jpg",
                "jpeg", "png", "heic", "mkv", "flac", "avif", "ogg",
            ]
            .contains(&ext.as_str())
            {
                0
            } else if preset == "fastest" {
                3
            } else if preset == "ultra" {
                2
            } else {
                1
            }
        }
        "zstd" => 1,
        "lzma2" => 2,
        "lz4" => 3,
        "deflate" => 4,
        _ => bail!("Unsupported compression algorithm"),
    })
}
pub fn level(p: &str) -> Result<u32> {
    Ok(match p {
        "store" => 0,
        "fastest" => 1,
        "fast" => 2,
        "normal" => 4,
        "maximum" => 7,
        "ultra" => 9,
        _ => bail!("Unknown preset"),
    })
}
pub fn compress(codec: u8, l: u32, src: Vec<u8>) -> Result<(u8, Vec<u8>)> {
    ensure!(
        l <= 9 && src.len() <= BLOCK,
        "Invalid compression parameters"
    );
    let out = match codec {
        0 => return Ok((0, src)),
        1 => zstd::bulk::compress(&src, [1, 1, 2, 3, 4, 6, 8, 10, 13, 16][l as usize])?,
        2 => {
            let mut opt = Lzma2Options::with_preset(l);
            opt.lzma_options.dict_size = BLOCK as u32;
            let mut w = Lzma2Writer::new(Vec::new(), opt);
            w.write_all(&src)?;
            w.finish()?
        }
        3 => lz4_flex::block::compress(&src),
        4 => {
            let mut w = DeflateEncoder::new(Vec::new(), Compression::new(l));
            w.write_all(&src)?;
            w.finish()?
        }
        _ => bail!("Unknown codec"),
    };
    Ok(if out.len() >= src.len() {
        (0, src)
    } else {
        (codec, out)
    })
}
pub fn decompress(codec: u8, buf: &[u8], raw: usize) -> Result<Vec<u8>> {
    ensure!(raw <= BLOCK && buf.len() <= BLOCK, "Oversized block");
    let mut v = Vec::with_capacity(raw);
    match codec {
        0 => v.extend_from_slice(buf),
        1 => v = zstd::bulk::decompress(buf, raw)?,
        2 => {
            Lzma2Reader::new(buf, BLOCK as u32, None)
                .take(raw as u64 + 1)
                .read_to_end(&mut v)?;
        }
        3 => {
            v.resize(raw, 0);
            ensure!(
                lz4_flex::block::decompress_into(buf, &mut v)? == raw,
                "LZ4 length mismatch"
            );
        }
        4 => {
            DeflateDecoder::new(buf)
                .take(raw as u64 + 1)
                .read_to_end(&mut v)?;
        }
        _ => bail!("Unknown codec"),
    }
    ensure!(v.len() == raw, "Block length mismatch");
    Ok(v)
}
#[test]
fn codecs() {
    for c in 0..=4 {
        let data = b"StarArchive roundtrip".repeat(1600);
        let (id, v) = compress(c, 5, data.clone()).unwrap();
        assert_eq!(id, c);
        assert_eq!(decompress(id, &v, data.len()).unwrap(), data);
    }
}
