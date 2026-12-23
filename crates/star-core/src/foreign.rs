use super::*;
pub fn pack(
    w: &mut File,
    paths: &[PathBuf],
    entries: &[Entry],
    ext: &str,
    level: u32,
    m: &mut Meter,
) -> Result<()> {
    if ext == "zip" {
        use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};
        let mut z = ZipWriter::new(w);
        for (p, e) in paths.iter().zip(entries) {
            m.p.current = e.path.clone();
            m.tick()?;
            let mut opt = SimpleFileOptions::default()
                .large_file(e.size >= u32::MAX as u64)
                .unix_permissions(e.mode);
            if e.dir {
                z.add_directory(&e.path, opt)?
            } else {
                opt = if level == 0 {
                    opt.compression_method(CompressionMethod::Stored)
                } else {
                    opt.compression_method(CompressionMethod::Deflated)
                        .compression_level(Some(level as i64))
                };
                z.start_file(&e.path, opt)?;
                let mut f = File::open(p)?;
                let mut buf = [0; 65536];
                loop {
                    let n = f.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    z.write_all(&buf[..n])?;
                    m.p.done += n as u64;
                    m.tick()?;
                }
            }
            m.p.files += 1;
        }
        z.finish()?;
    } else {
        let mut t = tar::Builder::new(w);
        t.follow_symlinks(false);
        for (p, e) in paths.iter().zip(entries) {
            m.p.current = e.path.clone();
            m.tick()?;
            t.append_path_with_name(p, &e.path)?;
            m.p.done += e.size;
            m.p.files += 1;
        }
        t.finish()?;
    }
    Ok(())
}
fn entry(name: &str, dir: bool, size: u64, packed: u64) -> Entry {
    Entry {
        path: name
            .trim_end_matches('/')
            .trim_start_matches("./")
            .to_owned(),
        dir,
        size,
        packed,
        ..Entry::default()
    }
}
pub fn read(j: &Job, m: &mut Meter) -> Result<Report> {
    let f = File::open(&j.archive)?;
    let packed = f.metadata()?.len();
    let name = j
        .archive
        .file_name()
        .context("Invalid path")?
        .to_string_lossy()
        .to_lowercase();
    let ext = name.rsplit('.').next().unwrap_or("");
    let mut entries = vec![];
    let mut seen = HashSet::new();
    let mut total = 0u64;
    let listing = matches!(j.action.as_str(), "list" | "info");
    let mut visit = |mut e: Entry, r: &mut dyn Read, unknown: bool| -> Result<()> {
        if e.path.is_empty() && e.dir {
            return Ok(());
        }
        validate(&e.path)?;
        ensure!(
            seen.insert(e.path.to_lowercase()),
            "Duplicate archive entry"
        );
        ensure!(
            entries.len() < j.max_files.min(COUNT) && e.size <= j.max_bytes - total,
            "Archive exceeds configured limits"
        );
        ensure!(!e.dir || e.size == 0, "Invalid directory size");
        if !listing || unknown {
            e.size = receive(j, &e, m, r, unknown)?
        }
        total += e.size;
        entries.push(e);
        Ok(())
    };
    match ext {
        "zip" => {
            let mut z = zip::ZipArchive::new(f)?;
            ensure!(z.len() <= j.max_files.min(COUNT), "Too many ZIP entries");
            for i in 0..z.len() {
                let mut v = z.by_index(i)?;
                ensure!(
                    !v.is_symlink() && !v.encrypted(),
                    "Unsupported ZIP link or encryption"
                );
                let e = entry(v.name(), v.is_dir(), v.size(), v.compressed_size());
                visit(e, &mut v, false)?;
            }
        }
        "rar" => {
            let mut limits = rar_reader::Limits::default();
            limits.max_total_size = limits.max_total_size.min(j.max_bytes);
            limits.max_entry_size = limits.max_entry_size.min(j.max_bytes);
            limits.max_entries = limits.max_entries.min(j.max_files.min(COUNT) as u32);
            let mut a = rar_reader::Archive::with_limits(f, limits)?;
            for i in 0..a.entries().len() {
                let x = &a.entries()[i];
                ensure!(
                    !x.is_link() && !x.encrypted && x.size <= j.max_bytes,
                    "Unsupported RAR entry or size"
                );
                let e = entry(&x.name, x.is_dir(), x.size, x.packed_size);
                if !listing && x.is_file() {
                    let mut tmp = tempfile::tempfile()?;
                    a.extract(i, &mut tmp)?;
                    tmp.rewind()?;
                    visit(e, &mut tmp, false)?
                } else {
                    visit(e, &mut io::empty(), false)?
                }
            }
        }
        "7z" => {
            let mut a = sevenz_rust2::ArchiveReader::new(f, sevenz_rust2::Password::empty())?;
            let convert = |x: &sevenz_rust2::ArchiveEntry| {
                entry(x.name(), x.is_directory(), x.size(), x.compressed_size)
            };
            if listing {
                for x in &a.archive().files {
                    visit(convert(x), &mut io::empty(), false)?
                }
            } else {
                a.for_each_entries(|x, r| {
                    visit(convert(x), r, false)
                        .map_err(|e| sevenz_rust2::Error::Other(e.to_string().into()))?;
                    Ok(true)
                })?;
            }
        }
        "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" => {
            let mut input: Box<dyn Read> = match ext {
                "gz" | "tgz" => Box::new(flate2::read::MultiGzDecoder::new(f)),
                "bz2" => Box::new(bzip2::read::MultiBzDecoder::new(f)),
                "xz" => Box::new(xz2::read::XzDecoder::new_stream(
                    f,
                    xz2::stream::Stream::new_stream_decoder(128 << 20, xz2::stream::CONCATENATED)?,
                )),
                "zst" => {
                    let mut d = zstd::Decoder::new(f)?;
                    d.window_log_max(27)?;
                    Box::new(d)
                }
                _ => Box::new(f),
            };
            if ext == "tar" || ext == "tgz" || name.ends_with(&format!(".tar.{ext}")) {
                let mut t = tar::Archive::new(input.take(j.max_bytes.saturating_add(1 << 26)));
                for item in t.entries()? {
                    let mut v = item?;
                    let ty = v.header().entry_type();
                    ensure!(
                        ty.is_file() || ty.is_dir(),
                        "TAR links and special files are unsupported"
                    );
                    let mut e = entry(
                        std::str::from_utf8(&v.path_bytes())?,
                        ty.is_dir(),
                        v.size(),
                        0,
                    );
                    e.mtime = v.header().mtime()?.try_into()?;
                    ensure!(e.mtime <= 253402300799, "Invalid timestamp");
                    visit(e, &mut v, false)?;
                }
                let mut tail = t.into_inner();
                io::copy(&mut tail, &mut io::sink())?;
                ensure!(tail.limit() != 0, "TAR expansion limit reached");
            } else {
                visit(
                    entry(
                        j.archive
                            .file_stem()
                            .context("Missing name")?
                            .to_str()
                            .context("Invalid name")?,
                        false,
                        0,
                        packed,
                    ),
                    &mut input,
                    true,
                )?;
            }
        }
        _ => bail!("Unrecognized archive or damaged STAR signature"),
    }
    ensure!(
        j.selected.is_empty() || entries.iter().any(|e| wanted(j, &e.path)),
        "Selection not found"
    );
    Ok(Report {
        entries,
        format: format!(
            "Imported · {}",
            if name.contains(".tar.") {
                format!("TAR.{}", ext.to_uppercase())
            } else {
                ext.to_uppercase()
            }
        ),
        bytes: total,
        packed,
        path: j.archive.clone(),
        ..Report::default()
    })
}
