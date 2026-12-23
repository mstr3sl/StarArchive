use star_core::{run, Job};
use star_crypto::{Cipher, Credentials};
use star_format::{Entry, Index};

pub fn exercise(data: &[u8]) {
    let Ok(name) = std::str::from_utf8(data) else {
        return;
    };
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("out");
    let archive = root.path().join("sample.star");
    let cr = Credentials::default();
    let cipher = Cipher::create(&cr, 1, false, 64, 3).unwrap();
    let mut bytes = cipher.header.to_vec();
    let idx = Index {
        entries: vec![Entry {
            path: name.to_owned(),
            ..Default::default()
        }],
        blocks: vec![],
    };
    idx.write(&cipher, &mut bytes).unwrap();
    std::fs::write(&archive, bytes).unwrap();
    let j = Job {
        archive,
        output: Some(output.clone()),
        action: "extract".into(),
        max_bytes: 1024,
        ..Job::default()
    };
    if run(&j, &cr, &|_| Ok(())).is_ok() {
        assert!(output
            .join(name)
            .canonicalize()
            .unwrap()
            .starts_with(output.canonicalize().unwrap()));
    }
}
