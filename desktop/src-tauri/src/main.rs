#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]
use star_core::{Credentials, Job, Report};
use std::{
    cell::Cell,
    path::PathBuf,
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, State};
type Control = Arc<AtomicU8>;
#[tauri::command]
fn startup() -> Vec<String> {
    #[cfg(target_os = "macos")]
    if let Some(path) = OPEN.lock().expect("Finder event queue").take() {
        return vec![path];
    }
    std::env::args().skip(1).collect()
}
#[tauri::command]
fn control(state: State<Control>, value: u8) {
    state.store(value, Ordering::Relaxed)
}
#[tauri::command]
fn protected(path: PathBuf) -> Result<bool, String> {
    star_core::protected(&path).map_err(|e| e.to_string())
}
#[tauri::command]
fn describe(paths: Vec<PathBuf>) -> Result<Vec<(PathBuf, bool, u64, u64)>, String> {
    paths
        .into_iter()
        .map(|p| {
            let m = p.symlink_metadata().map_err(|e| e.to_string())?;
            Ok((
                p,
                m.is_dir(),
                m.len(),
                m.modified()
                    .ok()
                    .and_then(|x| x.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|x| x.as_secs())
                    .unwrap_or(0),
            ))
        })
        .collect()
}
#[tauri::command]
async fn execute(
    app: AppHandle,
    state: State<'_, Control>,
    job: Job,
    password: String,
    keyfile: Option<PathBuf>,
) -> Result<Report, String> {
    let signal = state.inner().clone();
    signal.store(0, Ordering::Relaxed);
    let cred = Credentials {
        password: password.into(),
        keyfile,
    };
    #[cfg(target_os = "linux")]
    let notify = job.action != "list";
    let result = tauri::async_runtime::spawn_blocking(move || {
        let previous = Cell::new(Instant::now() - Duration::from_secs(1));
        star_core::run(&job, &cred, &|p| {
            while signal.load(Ordering::Relaxed) == 1 {
                std::thread::sleep(Duration::from_millis(80))
            }
            anyhow::ensure!(signal.load(Ordering::Relaxed) != 2, "Operation cancelled");
            if previous.get().elapsed().as_millis() >= 80 {
                app.emit("progress", p)?;
                previous.set(Instant::now());
            }
            Ok(())
        })
        .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    if notify && std::path::Path::new("/usr/bin/notify-send").is_file() {
        let status = std::process::Command::new("/usr/bin/notify-send")
            .args([
                "StarArchive",
                if result.is_ok() {
                    "Operation completed"
                } else {
                    "Operation stopped"
                },
            ])
            .status();
        if !status.is_ok_and(|x| x.success()) {
            eprintln!("Desktop notification unavailable")
        }
    }
    result
}
#[cfg(target_os = "macos")]
static OPEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
fn main() {
    tauri::Builder::default()
        .manage(Control::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            startup, control, protected, describe, execute
        ])
        .build(tauri::generate_context!())
        .expect("Unable to start StarArchive")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls, .. } = _event {
                if let Some(path) = urls.iter().find_map(|u| u.to_file_path().ok()) {
                    *OPEN.lock().expect("Finder event queue") =
                        Some(path.to_string_lossy().into_owned());
                    if let Err(e) = _app.emit("finder-open", ()) {
                        eprintln!("Finder event failed: {e}")
                    }
                }
            }
        });
}
