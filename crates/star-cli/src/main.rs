#![forbid(unsafe_code)]
use anyhow::{ensure, Result};
use clap::Parser;
use star_core::{protected, run, Credentials, Job};
use std::{
    io::{self, BufRead, Read},
    path::PathBuf,
};
use zeroize::Zeroizing;
/// StarArchive • Compress. Encrypt. Protect.
#[derive(Parser)]
#[command(name = "star", version)]
struct Args {
    #[arg(value_parser=["create","list","info","test","extract","repair"])]
    action: String,
    archive: PathBuf,
    /// Sources for create, member names for selective extraction
    inputs: Vec<PathBuf>,
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Prompt for a password, including when using a keyfile
    #[arg(long)]
    encrypt: bool,
    /// Read one password line from a protected pipe
    #[arg(long, conflicts_with = "encrypt")]
    password_stdin: bool,
    #[arg(long)]
    keyfile: Option<PathBuf>,
    #[arg(long)]
    aes: bool,
    #[arg(long)]
    visible_names: bool,
    #[arg(long,default_value="standard",value_parser=["standard","high","extreme"])]
    profile: String,
    #[arg(long)]
    kdf_mib: Option<u32>,
    #[arg(long)]
    iterations: Option<u32>,
    #[arg(long,default_value="normal",value_parser=["store","fastest","fast","normal","maximum","ultra"])]
    level: String,
    #[arg(long,default_value="auto",value_parser=["auto","store","zstd","lzma2","lz4","deflate"])]
    algorithm: String,
    #[arg(long, default_value_t = 0)]
    threads: usize,
    /// Compression worker budget in MiB
    #[arg(long, default_value_t = 256)]
    memory: u32,
    #[arg(long)]
    solid: bool,
    /// Volume size in bytes
    #[arg(long, default_value_t = 0)]
    split: u64,
    #[arg(long)]
    recovery: bool,
    #[arg(long,default_value_t=512<<30)]
    max_bytes: u64,
    #[arg(long, default_value_t = 1500000)]
    max_files: usize,
}
fn main() -> Result<()> {
    let a = Args::parse();
    let create = a.action == "create";
    let mut c = Credentials {
        keyfile: a.keyfile,
        ..Default::default()
    };
    let mut check = a.archive.clone();
    if a.action == "repair" {
        if check.extension().is_some_and(|x| x == "001") {
            check.set_extension("");
        }
        check.as_mut_os_string().push(".recovery");
    }
    let ask = a.encrypt || (!create && c.keyfile.is_none() && protected(&check)?);
    if a.password_stdin {
        io::stdin().lock().take(65537).read_line(&mut c.password)?;
        ensure!(c.password.len() <= 65536, "Password too long");
        while c.password.ends_with(['\n', '\r']) {
            c.password.pop();
        }
    } else if ask {
        c.password = Zeroizing::new(rpassword::prompt_password("Password: ")?);
        if create {
            let confirm = Zeroizing::new(rpassword::prompt_password("Confirm password: ")?);
            ensure!(confirm == c.password, "Passwords differ")
        }
    }
    ensure!(
        !(ask || a.password_stdin) || !c.password.is_empty(),
        "Empty password"
    );
    if create && c.present() {
        eprintln!(
            "Keep the password and required keyfile safe. Lost credentials cannot be recovered."
        )
    }
    ensure!(!create || !a.aes || c.present(), "AES requires credentials");
    let (mem, it) = match a.profile.as_str() {
        "high" => (256, 4),
        "extreme" => (512, 6),
        _ => (64, 3),
    };
    let selected = if create {
        vec![]
    } else {
        a.inputs
            .iter()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .collect()
    };
    ensure!(
        selected.is_empty() || a.action == "extract",
        "Member names are only allowed with extract"
    );
    let job = Job {
        action: a.action,
        archive: a.archive,
        inputs: a.inputs,
        selected,
        output: a.output,
        algorithm: a.algorithm,
        level: a.level,
        threads: a.threads,
        memory: a.memory,
        solid: a.solid,
        split: a.split,
        recovery: a.recovery,
        aes: a.aes,
        visible_names: a.visible_names,
        kdf_mib: a.kdf_mib.unwrap_or(mem),
        iterations: a.iterations.unwrap_or(it),
        max_bytes: a.max_bytes,
        max_files: a.max_files,
    };
    let r = run(&job, &c, &|_| Ok(()))?;
    if job.action == "list" {
        for e in &r.entries {
            println!(
                "{:>12} {:>12}  {}{}",
                e.size,
                e.packed,
                e.path,
                if e.dir { "/" } else { "" }
            );
        }
    }
    println!(
        "{} OK  {}  {}  {} bytes → {} bytes",
        job.action,
        r.path.display(),
        r.format,
        r.bytes,
        r.packed
    );
    if job.action == "info" {
        println!(
            "Entries: {}  Encryption: {}  Private names: {}",
            r.entries.len(),
            r.cipher,
            r.private
        )
    }
    Ok(())
}
