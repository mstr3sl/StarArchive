use star_crypto::{Cipher, Credentials};
use star_format::Index;
use std::io::Cursor;

pub fn exercise(data: &[u8]) {
    let cr = Credentials::default();
    let _ = Index::read(&mut Cursor::new(data), &cr);
    // Also cover parsing behind the plain checksum gate.
    let cipher = Cipher::create(&cr, 1, false, 64, 3).unwrap();
    let mut body = data.to_vec();
    cipher.process(u64::MAX, &mut body, true).unwrap();
    let mut bytes = cipher.header.to_vec();
    bytes.extend(&body);
    bytes.extend((body.len() as u64).to_le_bytes());
    let _ = Index::read(&mut Cursor::new(bytes), &cr);
}
