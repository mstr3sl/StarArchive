#![forbid(unsafe_code)]
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use star_compression as codec;
pub use star_crypto::Credentials;
use star_crypto::{Cipher, MAGIC};
pub use star_format::Entry;
use star_format::{Index, COUNT};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use tempfile::NamedTempFile;
mod foreign;
mod pack;
mod volumes;
#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Job {
    pub action: String,
    pub archive: PathBuf,
    pub inputs: Vec<PathBuf>,
    pub output: Option<PathBuf>,
    pub selected: Vec<String>,
    pub algorithm: String,
    pub level: String,
    pub threads: usize,
    pub memory: u32,
    pub solid: bool,
    pub split: u64,
    pub recovery: bool,
    pub aes: bool,
    pub visible_names: bool,
    pub kdf_mib: u32,
    pub iterations: u32,
    pub max_bytes: u64,
    pub max_files: usize,
}
impl Default for Job {
    fn default() -> Self {
        Self {
            action: "list".into(),
            archive: PathBuf::new(),
            inputs: vec![],
            output: None,
            selected: vec![],
            algorithm: "auto".into(),
            level: "normal".into(),
            threads: 0,
            memory: 256,
            solid: false,
            split: 0,
            recovery: false,
            aes: false,
            visible_names: false,
            kdf_mib: 64,
            iterations: 3,
            max_bytes: 512 << 30,
            max_files: COUNT,
        }
    }
}
#[derive(Default, Serialize, Clone)]
pub struct Report {
    pub format: String,
    pub entries: Vec<Entry>,
    pub bytes: u64,
    pub packed: u64,
    pub cipher: String,
    pub private: bool,
    pub path: PathBuf,
}
#[derive(Default, Clone, Serialize)]
pub struct Progress {
    pub current: String,
    pub files: usize,
    pub count: usize,
    pub done: u64,
    pub total: u64,
    pub packed: u64,
    pub seconds: f64,
}
type Callback<'a> = dyn Fn(Progress) -> Result<()> + 'a;
struct Meter<'a> {
    p: Progress,
    start: Instant,
    send: &'a Callback<'a>,
}
impl Meter<'_> {
    fn tick(&mut self) -> Result<()> {
        self.p.seconds = self.start.elapsed().as_secs_f64();
        (self.send)(self.p.clone())
    }
}
pub fn validate(path: &str) -> Result<()> {
    ensure!(
        !path.is_empty() && path.len() <= 4096 && path.split('/').count() <= 128,
        "Invalid path length or depth"
    );
    for part in path.split('/') {
        let base = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        ensure!(
            !part.is_empty()
                && part.len() <= 255
                && !part.ends_with(['.', ' '])
                && !part.chars().any(|c| c.is_control()
                    || "\\:<>\"|?*".contains(c)
                    || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
                && !matches!(
                    &*base,
                    "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
                )
                && !((base.starts_with("COM") || base.starts_with("LPT"))
                    && base.chars().count() == 4
                    && "0123456789¹²³".contains(base.chars().last().unwrap())),
            "Unsafe archive path: {path:?}"
        );
    }
    Ok(())
}
fn regular(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !m.is_symlink() && (m.is_file() || m.is_dir())
}
fn safe_dir(p: &Path) -> Result<()> {
    if p.as_os_str().is_empty() {
        return Ok(());
    }
    for dir in p.ancestors().collect::<Vec<_>>().into_iter().rev() {
        if dir.as_os_str().is_empty() {
            continue;
        }
        match fs::symlink_metadata(dir) {
            Ok(m) => ensure!(
                m.is_dir() && regular(&m),
                "Unsafe destination: {}",
                dir.display()
            ),
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir(dir)?,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
fn parent(p: &Path) -> &Path {
    p.parent()
        .filter(|x| !x.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
fn verify(entries: &[Entry], j: &Job) -> Result<u64> {
    ensure!(
        entries.len() <= j.max_files.min(COUNT),
        "File count limit exceeded"
    );
    let mut names = HashSet::new();
    let mut n = 0u64;
    for e in entries {
        validate(&e.path)?;
        ensure!(
            (-11644473600..=253402300799).contains(&e.mtime),
            "Timestamp out of range"
        );
        ensure!(
            names.insert(e.path.to_lowercase()),
            "Duplicate name: {}",
            e.path
        );
        ensure!(
            e.size <= j.max_bytes - n,
            "Expanded size exceeds configured limit"
        );
        n += e.size;
    }
    Ok(n)
}
#[allow(deprecated)] // File and directory timestamps on Windows.
fn attributes(p: &Path, e: &Entry) -> Result<()> {
    if e.mtime != 0 {
        filetime::set_file_mtime(p, filetime::FileTime::from_unix_time(e.mtime, 0))?
    }
    #[cfg(unix)]
    if e.mode != 0 {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(p, fs::Permissions::from_mode(e.mode & 0o777))?
    }
    #[cfg(windows)]
    if e.mode != 0 && e.mode & 0o222 == 0 {
        let mut perm = fs::metadata(p)?.permissions();
        perm.set_readonly(true);
        fs::set_permissions(p, perm)?
    }
    Ok(())
}
fn destination(j: &Job) -> PathBuf {
    j.output.clone().unwrap_or_else(|| {
        let mut p = j.archive.clone();
        if p.extension().is_some_and(|s| s == "001") {
            p.set_extension("");
        }
        if !p.set_extension("") || p == j.archive {
            p = j.archive.with_extension("extracted")
        }
        p
    })
}
fn wanted(j: &Job, path: &str) -> bool {
    j.selected.is_empty()
        || j.selected
            .iter()
            .any(|s| s == path || path.strip_prefix(s).is_some_and(|x| x.starts_with('/')))
}
fn receive(j: &Job, e: &Entry, m: &mut Meter, mut read: impl Read, unknown: bool) -> Result<u64> {
    m.p.current = e.path.clone();
    m.tick()?;
    let to_disk = j.action == "extract" && wanted(j, &e.path);
    let path = destination(j).join(&e.path);
    let mut temp = None;
    if to_disk {
        if e.dir {
            safe_dir(&path)?
        } else {
            safe_dir(parent(&path))?;
            ensure!(
                !path.try_exists()?,
                "Refusing to overwrite {}",
                path.display()
            );
            temp = Some(NamedTempFile::new_in(parent(&path))?);
        }
    }
    let mut buf = [0; 65536];
    let mut n = 0u64;
    loop {
        let got = read.read(&mut buf)?;
        if got == 0 {
            break;
        }
        ensure!(
            got as u64 <= j.max_bytes - m.p.done,
            "Extraction limit exceeded"
        );
        n += got as u64;
        ensure!(unknown || n <= e.size, "Data exceeds advertised size");
        if let Some(w) = temp.as_mut() {
            w.write_all(&buf[..got])?
        }
        m.p.done += got as u64;
        m.tick()?;
    }
    ensure!(unknown || n == e.size, "Truncated file: {}", e.path);
    if let Some(t) = temp {
        attributes(t.path(), e)?;
        t.persist_noclobber(&path)?;
    }
    m.p.files += 1;
    Ok(n)
}
pub fn protected(path: &Path) -> Result<bool> {
    let mut b = [0; 10];
    let mut f = File::open(path)?;
    Ok(f.read(&mut b)? == 10 && &b[..8] == MAGIC && b[9] != 0)
}
pub fn run(j: &Job, c: &Credentials, cb: &Callback) -> Result<Report> {
    let mut m = Meter {
        p: Progress::default(),
        start: Instant::now(),
        send: cb,
    };
    ensure!(!j.archive.as_os_str().is_empty(), "Choose an archive");
    match j.action.as_str() {
        "create" => return pack::create(j, c, &mut m),
        "repair" => return volumes::repair(j, c, cb),
        "list" | "info" | "extract" | "test" => {}
        _ => bail!("Unknown operation"),
    }
    let mut magic = [0; 8];
    let mut file = File::open(&j.archive)?;
    ensure!(file.metadata()?.is_file(), "Choose a regular archive file");
    if file.read(&mut magic)? != 8 || &magic != MAGIC {
        ensure!(!c.present(), "Only STAR credentials are supported");
        return foreign::read(j, &mut m);
    }
    let mut r = volumes::Parts::open(&j.archive)?;
    let (idx, cipher, packed) = Index::read(&mut r, c)?;
    let total = verify(&idx.entries, j)?;
    let report = Report {
        format: "STAR v1".into(),
        bytes: total,
        packed,
        cipher: ["None", "XChaCha20-Poly1305", "AES-256-GCM"][cipher.header[9] as usize].into(),
        private: cipher.header[10] & 1 != 0,
        path: j.archive.clone(),
        entries: idx.entries,
    };
    if j.action == "test" || j.action == "extract" {
        let mut stream = Blocks {
            r,
            cipher,
            blocks: idx.blocks.into_iter(),
            id: 0,
            pos: 100,
            buf: io::Cursor::new(vec![]),
        };
        m.p.total = report
            .entries
            .iter()
            .filter(|e| wanted(j, &e.path))
            .map(|e| e.size)
            .sum();
        m.p.count = report.entries.iter().filter(|e| wanted(j, &e.path)).count();
        ensure!(
            j.selected.is_empty() || m.p.count > 0,
            "Selection not found"
        );
        // Check the selected payload and output conflicts before publishing any member.
        if j.action == "extract" {
            let original = stream.blocks.clone();
            let mut pre = Meter {
                p: Progress {
                    total: m.p.total,
                    count: m.p.count,
                    ..Default::default()
                },
                start: m.start,
                send: cb,
            };
            for e in &report.entries {
                if !wanted(j, &e.path) {
                    stream.skip(e.size)?;
                    continue;
                }
                let path = destination(j).join(&e.path);
                if path.try_exists()? {
                    let md = fs::symlink_metadata(&path)?;
                    ensure!(
                        e.dir && md.is_dir() && regular(&md),
                        "Destination conflict: {}",
                        path.display()
                    );
                }
                pre.p.current = format!("Verifying {}", e.path);
                let mut reader = stream.by_ref().take(e.size);
                let mut buf = [0; 65536];
                while reader.limit() > 0 {
                    let n = reader.read(&mut buf)?;
                    ensure!(n > 0, "Truncated member");
                    pre.p.done += n as u64;
                    pre.tick()?;
                }
                pre.p.files += 1;
            }
            stream.blocks = original;
            stream.id = 0;
            stream.pos = 100;
            stream.buf = io::Cursor::new(vec![]);
        }
        let mut dirs = vec![];
        for e in &report.entries {
            if !wanted(j, &e.path) {
                stream.skip(e.size)?;
                continue;
            }
            if e.dir && j.action == "extract" {
                let p = destination(j).join(&e.path);
                if !p.try_exists()? {
                    dirs.push((p, e))
                }
            }
            m.p.packed += e.packed;
            receive(j, e, &mut m, stream.by_ref().take(e.size), false)?;
        }
        for (p, e) in dirs.into_iter().rev() {
            attributes(&p, e)?
        }
        m.tick()?;
    }
    Ok(report)
}
struct Blocks {
    r: volumes::Parts,
    cipher: Cipher,
    blocks: std::vec::IntoIter<(u8, u32, u32)>,
    id: u64,
    pos: u64,
    buf: io::Cursor<Vec<u8>>,
}
impl Blocks {
    fn load(&mut self, skip: &mut u64) -> Result<bool> {
        let Some((code, n, len)) = self.blocks.next() else {
            return Ok(false);
        };
        let offset = self.pos;
        self.pos += len as u64;
        self.id += 1;
        if *skip >= n as u64 {
            *skip -= n as u64;
            return Ok(true);
        }
        self.r.seek(SeekFrom::Start(offset))?;
        let mut bytes = vec![0; len as usize];
        self.r.read_exact(&mut bytes)?;
        self.cipher.process(self.id, &mut bytes, false)?;
        self.buf = io::Cursor::new(codec::decompress(code, &bytes, n as usize)?);
        self.buf.set_position(*skip);
        *skip = 0;
        Ok(true)
    }
    fn skip(&mut self, mut n: u64) -> Result<()> {
        let step = n.min(self.buf.get_ref().len() as u64 - self.buf.position());
        self.buf.set_position(self.buf.position() + step);
        n -= step;
        while n != 0 {
            ensure!(self.load(&mut n)?, "Truncated data")
        }
        Ok(())
    }
}
impl Read for Blocks {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.buf.position() == self.buf.get_ref().len() as u64
            && !self.load(&mut 0).map_err(io::Error::other)?
        {
            return Ok(0);
        }
        self.buf.read(out)
    }
}
