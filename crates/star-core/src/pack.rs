use super::*;
use rayon::prelude::*;
use walkdir::WalkDir;
fn scan(j: &Job, m: &mut Meter) -> Result<(Vec<PathBuf>, Vec<Entry>)> {
    let mut paths = vec![];
    let mut entries = vec![];
    for input in &j.inputs {
        ensure!(
            regular(&fs::symlink_metadata(input)?),
            "Links and special files are unsupported"
        );
        let root = input.canonicalize()?;
        let base = root.parent().context("Choose a folder inside the drive")?;
        for item in WalkDir::new(&root).sort_by_file_name() {
            let path = item?.into_path();
            let meta = fs::symlink_metadata(&path)?;
            ensure!(
                regular(&meta),
                "Unsupported link or special file: {}",
                path.display()
            );
            let dir = meta.is_dir();
            #[cfg(unix)]
            let mode = {
                use std::os::unix::fs::PermissionsExt;
                meta.permissions().mode() & 0o777
            };
            #[cfg(not(unix))]
            let mode = if dir {
                0o755
            } else if meta.permissions().readonly() {
                0o444
            } else {
                0o644
            };
            let name = path
                .strip_prefix(base)?
                .to_str()
                .context("Non-Unicode filename")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            validate(&name)?;
            m.p.current = name.clone();
            m.tick()?;
            entries.push(Entry {
                path: name,
                dir,
                size: if dir { 0 } else { meta.len() },
                mtime: filetime::FileTime::from_system_time(meta.modified()?).unix_seconds(),
                mode,
                packed: 0,
            });
            paths.push(path);
            ensure!(paths.len() <= COUNT, "Too many entries");
        }
    }
    ensure!(!entries.is_empty(), "Add files or folders first");
    m.p.total = verify(
        &entries,
        &Job {
            max_bytes: u64::MAX,
            ..Job::default()
        },
    )?;
    m.p.count = entries.len();
    Ok((paths, entries))
}
fn flush(
    batch: &mut Vec<(u8, Vec<u8>)>,
    pool: &rayon::ThreadPool,
    level: u32,
    c: &Cipher,
    idx: &mut Index,
    w: &mut File,
    m: &mut Meter,
) -> Result<()> {
    let start = idx.blocks.len() as u64;
    let encoded = pool.install(|| {
        batch
            .par_drain(..)
            .enumerate()
            .map(|(i, (code, v))| -> Result<_> {
                let raw = v.len() as u32;
                let (id, mut buf) = codec::compress(code, level, v)?;
                c.process(start + i as u64 + 1, &mut buf, true)?;
                Ok(((id, raw, buf.len() as u32), buf))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    for (desc, bytes) in encoded {
        idx.blocks.push(desc);
        ensure!(idx.blocks.len() <= COUNT, "Block limit exceeded");
        w.write_all(&bytes)?;
        m.p.packed += bytes.len() as u64;
        m.tick()?
    }
    Ok(())
}
pub fn create(j: &Job, cred: &Credentials, m: &mut Meter) -> Result<Report> {
    ensure!(!j.archive.try_exists()?, "Archive already exists");
    let (paths, entries) = scan(j, m)?;
    safe_dir(parent(&j.archive))?;
    let mut temp = NamedTempFile::new_in(parent(&j.archive))?;
    let ext = j
        .archive
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let level = codec::level(&j.level)?;
    let mut report = Report {
        bytes: m.p.total,
        path: j.archive.clone(),
        ..Report::default()
    };
    if matches!(ext.as_str(), "zip" | "tar") {
        ensure!(
            !cred.present() && !j.recovery && j.split == 0 && !j.solid && j.algorithm == "auto",
            "Encryption, splitting, codec, solid and recovery options require STAR"
        );
        foreign::pack(temp.as_file_mut(), &paths, &entries, &ext, level, m)?;
        report.format = ext.to_ascii_uppercase();
    } else {
        ensure!(ext == "star", "Use a .star, .zip or .tar extension");
        let c = Cipher::create(
            cred,
            if j.aes { 2 } else { 1 },
            !j.visible_names,
            j.kdf_mib,
            j.iterations,
        )?;
        let w = temp.as_file_mut();
        w.write_all(&c.header)?;
        m.p.packed = 100;
        let mut idx = Index {
            entries,
            blocks: vec![],
        };
        ensure!(
            (64..=32768).contains(&j.memory) && j.threads <= 128,
            "Invalid resource limits"
        );
        let threads = if j.threads == 0 {
            std::thread::available_parallelism()?.get()
        } else {
            j.threads
        }
        .min((j.memory / 64) as usize);
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()?;
        let mut batch = vec![];
        let mut pending = vec![];
        let mut current = 0;
        for (i, path) in paths.iter().enumerate() {
            let e = &idx.entries[i];
            let size = e.size;
            m.p.current = e.path.clone();
            if !e.dir {
                let code = codec::choose(&j.algorithm, &j.level, &e.path)?;
                ensure!(regular(&fs::symlink_metadata(path)?), "Input changed");
                let mut input = File::open(path)?;
                let mut left = size;
                while left > 0 {
                    if !pending.is_empty() && current != code {
                        batch.push((current, std::mem::take(&mut pending)));
                    }
                    current = code;
                    let old = pending.len();
                    let n = (codec::BLOCK - old).min(left as usize);
                    pending.resize(old + n, 0);
                    input.read_exact(&mut pending[old..])?;
                    left -= n as u64;
                    m.p.done += n as u64;
                    if pending.len() == codec::BLOCK || !j.solid {
                        batch.push((code, std::mem::take(&mut pending)))
                    }
                    if batch.len() >= threads
                        && (batch.len() >= 256
                            || batch.last().is_some_and(|(_, v)| v.len() >= 16384)
                            || batch.iter().map(|(_, v)| v.len()).sum::<usize>()
                                >= threads * codec::BLOCK)
                    {
                        flush(&mut batch, &pool, level, &c, &mut idx, w, m)?
                    }
                    m.tick()?;
                }
                ensure!(
                    input.read(&mut [0])? == 0,
                    "File changed during compression"
                );
            }
            m.p.files += 1;
            m.tick()?;
        }
        if !pending.is_empty() {
            batch.push((current, pending))
        }
        flush(&mut batch, &pool, level, &c, &mut idx, w, m)?;
        idx.write(&c, w)?;
        report.format = "STAR v1".into();
    }
    report.packed = temp.as_file().metadata()?.len();
    m.p.packed = report.packed;
    m.tick()?;
    report.path = volumes::publish(temp, j, m)?;
    Ok(report)
}
