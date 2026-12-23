use star_core::*;
use std::{fs, path::Path};
fn call(j: &Job, c: &Credentials) -> anyhow::Result<Report> {
    run(j, c, &|_| Ok(()))
}
fn setup(root: &Path) -> Job {
    let folder = root.join("夢 Δ");
    fs::create_dir_all(folder.join("empty")).unwrap();
    fs::write(folder.join("zero"), []).unwrap();
    fs::write(folder.join("data"), b"repeated words".repeat(160000)).unwrap();
    fs::write(folder.join("end"), "other").unwrap();
    Job {
        archive: root.join("a.star"),
        action: "create".into(),
        inputs: vec![folder],
        solid: true,
        ..Default::default()
    }
}
#[test]
fn roundtrips() {
    for ext in ["star", "zip", "tar"] {
        let d = tempfile::tempdir().unwrap();
        let mut j = setup(d.path());
        j.archive.set_extension(ext);
        j.solid = ext == "star";
        let c = Credentials::default();
        call(&j, &c).unwrap();
        j.action = "extract".into();
        let r = call(&j, &c).unwrap();
        assert_eq!(r.entries.len(), 5);
        assert_eq!(
            fs::read(d.path().join("a/夢 Δ/data")).unwrap(),
            b"repeated words".repeat(160000)
        );
        assert!(d.path().join("a/夢 Δ/empty").is_dir());
        assert!(call(&j, &c).is_err());
    }
}
#[test]
fn authenticated() {
    for aes in [true, false] {
        let d = tempfile::tempdir().unwrap();
        let mut j = setup(d.path());
        j.aes = aes;
        j.visible_names = aes;
        let key = d.path().join("key");
        fs::write(&key, "fixture key").unwrap();
        let mut c = Credentials {
            password: String::from("test only").into(),
            keyfile: Some(key),
        };
        call(&j, &c).unwrap();
        j.action = "test".into();
        call(&j, &c).unwrap();
        c.password.push('x');
        assert!(call(&j, &c).is_err());
        c.password.pop();
        let data = fs::read(&j.archive).unwrap();
        assert_eq!(data.windows(4).any(|b| b == b"data"), aes);
        for i in [0, 36, 100, data.len() - 26, data.len() - 1] {
            let mut bad = data.clone();
            bad[i] ^= 32;
            fs::write(&j.archive, bad).unwrap();
            assert!(call(&j, &c).is_err());
        }
    }
}
#[test]
fn volumes() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    j.split = 70000;
    j.recovery = true;
    j.algorithm = "store".into();
    let c = Credentials::default();
    let p = call(&j, &c).unwrap().path;
    j.archive = p;
    j.action = "extract".into();
    j.selected = vec!["夢 Δ/end".into()];
    call(&j, &c).unwrap();
    assert_eq!(fs::read(d.path().join("a/夢 Δ/end")).unwrap(), b"other");
    assert!(!d.path().join("a/夢 Δ/data").exists());
    fs::write(&j.archive, "corrupt").unwrap();
    j.action = "repair".into();
    call(&j, &c).unwrap();
}
#[test]
fn paths() {
    for p in [
        "../x",
        "/x",
        "x:evil",
        "C:\\x",
        "./z",
        "a//b",
        "nul.txt",
        "f/PRN",
        "x.",
        "LPT1.abc",
        "com¹",
        "a/\u{202e}exe",
    ] {
        assert!(validate(p).is_err(), "{p}")
    }
}
#[test]
fn limits() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let c = Credentials::default();
    call(&j, &c).unwrap();
    j.action = "extract".into();
    j.max_bytes = 128;
    assert!(call(&j, &c).is_err());
    j.max_bytes = u64::MAX;
    j.max_files = 2;
    assert!(call(&j, &c).is_err());
}
#[test]
#[ignore]
fn over_four_gib() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let n = (1u64 << 32) + 12345;
    fs::File::create(j.inputs[0].join("large"))
        .unwrap()
        .set_len(n)
        .unwrap();
    let c = Credentials::default();
    call(&j, &c).unwrap();
    j.action = "test".into();
    assert!(call(&j, &c).unwrap().bytes > n);
}

#[test]
fn cancellation_does_not_publish() {
    let d = tempfile::tempdir().unwrap();
    let j = setup(d.path());
    assert!(run(&j, &Credentials::default(), &|p| {
        anyhow::ensure!(p.done == 0, "cancel");
        Ok(())
    })
    .is_err());
    assert!(!j.archive.exists());
}
#[test]
fn reject_bad_header_and_corruption() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let c = Credentials::default();
    call(&j, &c).unwrap();
    j.action = "test".into();
    let mut bytes = fs::read(&j.archive).unwrap();
    bytes[101] ^= 1;
    fs::write(&j.archive, &bytes).unwrap();
    assert!(call(&j, &c).is_err());
    bytes[9] = 1;
    bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    bytes[16..20].copy_from_slice(&4u32.to_le_bytes());
    fs::write(&j.archive, &bytes).unwrap();
    let secret = Credentials {
        password: String::from("fixture").into(),
        keyfile: None,
    };
    assert!(call(&j, &secret)
        .err()
        .unwrap()
        .to_string()
        .contains("Unsafe Argon2"));
}
#[test]
fn header_detection_and_keyfile() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let path = d.path().join("key.dat");
    fs::write(&path, b"fixture key").unwrap();
    let c = Credentials {
        keyfile: Some(path.clone()),
        ..Default::default()
    };
    call(&j, &c).unwrap();
    let dest = d.path().join("renamed.bin");
    fs::rename(j.archive, &dest).unwrap();
    j.archive = dest;
    j.action = "test".into();
    call(&j, &c).unwrap();
    fs::write(&path, b"other fixture").unwrap();
    assert!(call(&j, &c).is_err());
}
#[test]
fn byte_for_byte_all_algorithms() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let c = Credentials::default();
    for a in ["store", "lz4", "lzma2", "zstd", "deflate"] {
        j.archive = d.path().join(format!("{a}.star"));
        j.algorithm = a.into();
        j.action = "create".into();
        call(&j, &c).unwrap();
        j.action = "extract".into();
        call(&j, &c).unwrap();
        assert_eq!(
            fs::read(d.path().join(a).join("夢 Δ/data")).unwrap(),
            fs::read(j.inputs[0].join("data")).unwrap()
        );
    }
}

#[test]
fn late_damage_leaves_destination_untouched() {
    let d = tempfile::tempdir().unwrap();
    let mut j = setup(d.path());
    let c = Credentials::default();
    j.solid = false;
    call(&j, &c).unwrap();
    let mut bytes = fs::read(&j.archive).unwrap();
    let end = bytes.len() - 8;
    let index = u64::from_le_bytes(bytes[end..].try_into().unwrap()) as usize;
    bytes[end - index - 1] ^= 1;
    fs::write(&j.archive, bytes).unwrap();
    j.action = "extract".into();
    assert!(call(&j, &c).is_err());
    assert!(!d.path().join("a").exists());
}
