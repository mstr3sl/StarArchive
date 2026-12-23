use super::*;
pub struct Parts {
    parts: Vec<(u64, PathBuf)>,
    len: u64,
    pos: u64,
    open: Option<(usize, File)>,
}
fn suffix(p: &Path, s: &str) -> PathBuf {
    let mut a = p.as_os_str().to_owned();
    a.push(s);
    a.into()
}
impl Parts {
    pub fn open(path: &Path) -> Result<Self> {
        let mut parts = vec![];
        let mut len = 0u64;
        for i in 1..=100000 {
            let p = if i == 1 {
                path.to_owned()
            } else {
                path.with_extension(format!("{i:03}"))
            };
            if i > 1 && !p.try_exists()? {
                break;
            }
            let meta = fs::symlink_metadata(&p)?;
            ensure!(
                meta.is_file() && regular(&meta) && meta.len() > 0,
                "Invalid volume"
            );
            parts.push((len, p));
            len = len
                .checked_add(meta.len())
                .context("Volume size overflow")?;
            if path.extension().is_none_or(|x| x != "001") {
                break;
            }
        }
        Ok(Self {
            parts,
            len,
            pos: 0,
            open: None,
        })
    }
}
impl Seek for Parts {
    fn seek(&mut self, s: SeekFrom) -> io::Result<u64> {
        let n = match s {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => self.len.checked_add_signed(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
        };
        self.pos = n
            .filter(|n| *n <= self.len)
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        Ok(self.pos)
    }
}
impl Read for Parts {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.len {
            return Ok(0);
        }
        let i = self.parts.partition_point(|v| v.0 <= self.pos) - 1;
        if self.open.as_ref().is_none_or(|o| o.0 != i) {
            self.open = Some((i, File::open(&self.parts[i].1)?))
        }
        let f = &mut self.open.as_mut().unwrap().1;
        f.seek(SeekFrom::Start(self.pos - self.parts[i].0))?;
        let n = f.read(b)?;
        self.pos += n as u64;
        Ok(n)
    }
}
fn copy(r: &mut impl Read, path: &Path, count: u64, m: &mut Meter) -> Result<NamedTempFile> {
    let mut temp = NamedTempFile::new_in(parent(path))?;
    m.p.current = path.display().to_string();
    let mut b = vec![0; 1024 * 1024];
    let mut left = count;
    while left != 0 {
        m.tick()?;
        let n = left.min(b.len() as u64) as usize;
        r.read_exact(&mut b[..n])?;
        temp.write_all(&b[..n])?;
        left -= n as u64;
    }
    temp.as_file().sync_all()?;
    Ok(temp)
}
pub fn publish(mut temp: NamedTempFile, j: &Job, m: &mut Meter) -> Result<PathBuf> {
    let p = &j.archive;
    let len = temp.as_file().metadata()?.len();
    temp.as_file().sync_all()?;
    let backup = suffix(p, ".recovery");
    if j.recovery {
        ensure!(!backup.try_exists()?, "Recovery file exists")
    }
    let out = if j.split == 0 {
        p.clone()
    } else {
        ensure!(
            j.split >= 65536 && len.div_ceil(j.split) <= 100000,
            "Split size too small"
        );
        let mut left = len;
        temp.rewind()?;
        let mut pending = vec![];
        for i in 1..=len.div_ceil(j.split) {
            let path = suffix(p, &format!(".{i:03}"));
            ensure!(!path.try_exists()?, "Volume exists");
            let n = left.min(j.split);
            let part = copy(&mut temp, &path, n, m)?.into_temp_path();
            pending.push((part, path));
            left -= n;
        }
        ensure!(
            !suffix(p, &format!(".{:03}", pending.len() + 1)).try_exists()?,
            "Conflicting volumes"
        );
        for (part, path) in pending {
            part.persist_noclobber(path)?;
        }
        suffix(p, ".001")
    };
    if j.split == 0 {
        if j.recovery {
            temp.rewind()?;
            copy(&mut temp, &backup, len, m)?.persist_noclobber(&backup)?;
        }
        temp.persist_noclobber(p)?;
    } else if j.recovery {
        temp.persist_noclobber(&backup)?;
    }
    Ok(out)
}
pub fn repair(j: &Job, c: &Credentials, cb: &Callback) -> Result<Report> {
    let p = if j.archive.extension().is_some_and(|s| s == "001") {
        j.archive.with_extension("")
    } else {
        j.archive.clone()
    };
    let recovery = suffix(&p, ".recovery");
    let out = j
        .output
        .clone()
        .unwrap_or_else(|| p.with_extension("repaired.star"));
    safe_dir(parent(&out))?;
    let mut src = File::open(recovery).context("A .recovery replica is required")?;
    let len = src.metadata()?.len();
    let temp = copy(
        &mut src,
        &out,
        len,
        &mut Meter {
            p: Progress::default(),
            send: cb,
            start: Instant::now(),
        },
    )?;
    let mut report = run(
        &Job {
            archive: temp.path().into(),
            action: "test".into(),
            selected: vec![],
            ..j.clone()
        },
        c,
        cb,
    )?;
    ensure!(report.format == "STAR v1", "Invalid recovery file");
    temp.persist_noclobber(&out)?;
    report.path = out;
    Ok(report)
}
