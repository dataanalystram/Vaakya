//! Native shell. One window (`main`) that starts on the bundled offline shell page, checks whether
//! the web app is reachable, and navigates to it. Both the shell page and the web app's exact origin
//! get the same narrow set of on-device commands (capabilities/*.json):
//!
//! * probe        — `probe_media` (ffprobe + decode test, vaakya-render::media::inspect), `device_caps`
//! * transcription — `transcribe_local` (file → ffmpeg → whisper.cpp), `transcribe_pcm` (raw 16 kHz
//!   f32 PCM over binary IPC, works without ffmpeg — the mobile path), model download/delete
//! * export       — `export_local` (vaakya-render::render; 4K/60 only with a verified plan token)
//!
//! File access is limited to paths the user picked in a native dialog during this session
//! (`pick_media`, `pick_export_path`); the webview has no fs/shell/http plugin permissions.

mod commands;
mod config;
mod entitlements;
mod models;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use url::Url;

pub use config::PRODUCT_NAME;

/// Commands the remote web app may call (mirrors capabilities/remote-web.json).
pub(crate) const REMOTE_PERMISSIONS: &[&str] = &[
    "core:event:allow-listen",
    "core:event:allow-unlisten",
    "allow-app-info",
    "allow-device-caps",
    "allow-open-offline-shell",
    "allow-pick-media",
    "allow-pick-export-path",
    "allow-save-text",
    "allow-probe-media",
    "allow-list-models",
    "allow-download-model",
    "allow-cancel-download",
    "allow-delete-model",
    "allow-transcribe-local",
    "allow-transcribe-pcm",
    "allow-export-local",
];

pub struct AppState {
    pub web_url: Url,
    pub shell_url: Mutex<Option<Url>>,
    pub models_dir: PathBuf,
    pub fonts_dir: Option<PathBuf>,
    /// Canonical paths the user picked to read (media) this session.
    pub inputs: Mutex<HashSet<PathBuf>>,
    /// Paths the user picked to write (exports) this session.
    pub outputs: Mutex<HashSet<PathBuf>>,
    pub downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
    #[cfg(feature = "local-asr")]
    pub asr: Mutex<Option<(String, Arc<vaakya_asr::WhisperAsr>)>>,
}

fn is_shell_url(u: &Url) -> bool {
    u.scheme() == "tauri" || u.host_str() == Some("tauri.localhost")
}

fn nav_allowed(u: &Url, web: &Url) -> bool {
    if is_shell_url(u) || u.origin() == web.origin() {
        return true;
    }
    u.scheme() == "https"
        && u
            .host_str()
            .map(|h| config::EXTRA_NAV_HOSTS.contains(&h))
            .unwrap_or(false)
}

/// Desktop: let the engine's `Command::new("ffmpeg")` find a bundled sidecar next to the executable
/// (and an explicit `VAAKYA_FFMPEG_DIR`) before the system PATH.
#[cfg(desktop)]
fn prefer_bundled_ffmpeg() {
    let mut dirs: Vec<PathBuf> = vec![];
    if let Ok(d) = std::env::var("VAAKYA_FFMPEG_DIR") {
        dirs.push(PathBuf::from(d));
    }
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) {
        dirs.push(d);
    }
    if let Some(old) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&old));
    }
    if let Ok(joined) = std::env::join_paths(dirs) {
        // Runs in `setup`, before any worker thread reads the environment.
        std::env::set_var("PATH", joined);
    }
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let paths = app.path();
    let web_url = config::resolve_web_url(paths.app_config_dir().ok().as_deref());
    let models_dir = paths.app_data_dir()?.join("models");
    let fonts_dir = paths
        .resource_dir()
        .ok()
        .map(|d| d.join("fonts"))
        .filter(|d| d.join("manifest.json").exists() || d.join("manifest.full.json").exists());
    if let Some(d) = &fonts_dir {
        if std::env::var_os("VAAKYA_FONTS_DIR").is_none() {
            std::env::set_var("VAAKYA_FONTS_DIR", d);
        }
    }
    #[cfg(desktop)]
    prefer_bundled_ffmpeg();

    // A non-default web URL (validated: https or loopback http) gets the same narrow remote
    // capability as the production origin.
    let default_origin = Url::parse(config::DEFAULT_WEB_URL)?.origin();
    if web_url.origin() != default_origin {
        let mut cap = tauri::ipc::CapabilityBuilder::new("remote-web-configured")
            .remote(config::origin_pattern(&web_url))
            .window("main");
        for p in REMOTE_PERMISSIONS {
            cap = cap.permission(*p);
        }
        app.add_capability(cap)?;
    }

    // Manage state before the window exists so the shell's first IPC call always finds it.
    let nav_web = web_url.clone();
    app.manage(AppState {
        web_url,
        shell_url: Mutex::new(None),
        models_dir,
        fonts_dir,
        inputs: Mutex::new(HashSet::new()),
        outputs: Mutex::new(HashSet::new()),
        downloads: Mutex::new(HashMap::new()),
        #[cfg(feature = "local-asr")]
        asr: Mutex::new(None),
    });

    let builder = WebviewWindowBuilder::new(&*app, "main", WebviewUrl::App("index.html".into()))
        .on_navigation(move |u| nav_allowed(u, &nav_web));
    #[cfg(desktop)]
    let builder = builder
        .title(PRODUCT_NAME)
        .inner_size(1280.0, 820.0)
        .min_inner_size(760.0, 560.0);
    let window = builder.build()?;
    *app.state::<AppState>().shell_url.lock().unwrap() = window.url().ok();
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // ureq (model downloads, online check) uses the process-wide rustls provider.
    let _ = rustls::crypto::ring::default_provider().install_default();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| setup(app))
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::device_caps,
            commands::check_online,
            commands::open_web_app,
            commands::open_offline_shell,
            commands::pick_media,
            commands::pick_export_path,
            commands::save_text,
            commands::probe_media,
            commands::list_models,
            commands::download_model,
            commands::cancel_download,
            commands::delete_model,
            commands::transcribe_local,
            commands::transcribe_pcm,
            commands::export_local,
        ])
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_allowlist() {
        let web = Url::parse("https://vaakya.pages.dev").unwrap();
        let ok = |s: &str| nav_allowed(&Url::parse(s).unwrap(), &web);
        assert!(ok("tauri://localhost/index.html"));
        assert!(ok("http://tauri.localhost/index.html"));
        assert!(ok("https://vaakya.pages.dev/editor?x=1"));
        assert!(ok("https://accounts.google.com/o/oauth2/v2/auth"));
        assert!(!ok("http://vaakya.pages.dev/")); // scheme differs → different origin
        assert!(!ok("https://evil.example/"));
        assert!(!ok("https://preview.vaakya.pages.dev/"));
        assert!(!ok("http://accounts.google.com/"));
    }

    #[test]
    fn remote_permissions_match_capability_file() {
        let cap: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/remote-web.json")).unwrap();
        let listed: Vec<&str> = cap["permissions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(listed, REMOTE_PERMISSIONS);
    }
}
