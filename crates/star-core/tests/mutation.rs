use star_core::{validate, Credentials};
use star_crypto::Cipher;
use star_format::{Entry, Index};
use std::io::Cursor;
#[test]
fn fuzz_index_and_names() {
    let c = Credentials::default();
    let cipher = Cipher::create(&c, 1, false, 64, 3).unwrap();
    let idx = Index {
        entries: vec![Entry {
            path: "sample/file".into(),
            ..Default::default()
        }],
        blocks: vec![],
    };
    let mut good = cipher.header.to_vec();
    idx.write(&cipher, &mut good).unwrap();
    let mut seed = 31u32;
    for i in 0..10000 {
        let mut mutated = good.clone();
        for _ in 0..=i % 9 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = seed as usize % mutated.len();
            mutated[n] ^= (seed >> 24) as u8;
        }
        if i % 3 == 0 {
            mutated.truncate(i % good.len())
        }
        if i % 3 == 1 {
            let mut body = mutated[100..good.len() - 40].to_vec();
            let _ = validate(&String::from_utf8_lossy(&body));
            cipher.process(u64::MAX, &mut body, true).unwrap();
            mutated = good[..100].to_vec();
            mutated.extend(&body);
            mutated.extend((body.len() as u64).to_le_bytes());
        }
        let _ = Index::read(&mut Cursor::new(mutated), &c);
    }
}
