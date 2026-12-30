//! IPC commands. Every command returns `Result<T, String>`; the string is a user-presentable sentence.
//! Blocking work (dialogs, ffmpeg, whisper, render, downloads) runs on `spawn_blocking`.

use crate::{config, entitlements, models, AppState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use vaakya_core::segment::{self, Cue, SegmentParams};
use vaakya_core::{export, Transcript};

type R<T> = Result<T, String>;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("worker failed: {e}"))?
}

/// The engine's decode/probe/render shell out to ffmpeg/ffprobe. iOS forbids spawning processes,
/// so those paths are unavailable there until the engine links ffmpeg as a library.
fn ffmpeg_path_supported() -> R<()> {
    if cfg!(target_os = "ios") {
        return Err("This needs ffmpeg, which can't run as a separate program on iOS yet. \
                    Use transcribe_pcm (audio decoded in the page) or cloud export."
            .into());
    }
    Ok(())
}

fn tool_available(bin: &str) -> bool {
    if cfg!(target_os = "ios") {
        return false;
    }
    std::process::Command::new(bin)
        .arg("-version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn require_input(state: &AppState, path: &str) -> R<PathBuf> {
    let p = std::fs::canonicalize(path).map_err(|_| "That file is no longer available.".to_string())?;
    if state.inputs.lock().unwrap().contains(&p) {
        Ok(p)
    } else {
        Err("Pick the file with the Open button first (the app only reads files you choose).".into())
    }
}

fn require_output(state: &AppState, path: &Path) -> R<PathBuf> {
    let p = canonical_target(path).ok_or("Choose where to save with the Save button first.")?;
    if state.outputs.lock().unwrap().contains(&p) {
        Ok(p)
    } else {
        Err("Choose where to save with the Save button first.".into())
    }
}

/// Canonical form of a path that may not exist yet (canonical parent + file name).
fn canonical_target(path: &Path) -> Option<PathBuf> {
    let parent = std::fs::canonicalize(path.parent()?).ok()?;
    Some(parent.join(path.file_name()?))
}

// ───────────────────────────── info / navigation ─────────────────────────────

#[derive(Serialize)]
pub struct AppInfo {
    product_name: &'static str,
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    web_url: String,
    local_asr: bool,
    indic_onnx: bool,
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        product_name: config::PRODUCT_NAME,
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        web_url: state.web_url.to_string(),
        local_asr: cfg!(feature = "local-asr"),
        indic_onnx: cfg!(feature = "indic-onnx"),
    }
}

#[derive(Serialize)]
pub struct DeviceCaps {
    cpus: usize,
    ffmpeg: bool,
    ffprobe: bool,
    fonts: bool,
    can_probe: bool,
    can_transcribe_files: bool,
    can_transcribe_pcm: bool,
    can_export: bool,
    /// Device-export ceiling without a plan token (Free plan).
    free_limits: vaakya_render::Entitlements,
    models_downloaded: Vec<&'static str>,
}

#[tauri::command]
pub async fn device_caps(state: State<'_, AppState>) -> R<DeviceCaps> {
    let models_dir = state.models_dir.clone();
    let fonts = state.fonts_dir.is_some() || vaakya_render::FontDb::open_default().is_ok();
    blocking(move || {
        let ffmpeg = tool_available("ffmpeg");
        let ffprobe = tool_available("ffprobe");
        let asr = cfg!(feature = "local-asr");
        Ok(DeviceCaps {
            cpus: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
            ffmpeg,
            ffprobe,
            fonts,
            can_probe: ffmpeg && ffprobe,
            can_transcribe_files: asr && ffmpeg,
            can_transcribe_pcm: asr,
            can_export: ffmpeg && ffprobe && fonts,
            free_limits: entitlements::free(config::PLAN_LIMITS_JSON, None).entitlements,
            models_downloaded: models::status(&models_dir)
                .into_iter()
                .filter(|m| m.downloaded)
                .map(|m| m.spec.id)
                .collect(),
        })
    })
    .await
}

#[tauri::command]
pub async fn check_online(state: State<'_, AppState>) -> R<bool> {
    let url = state.web_url.to_string();
    blocking(move || {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(4)))
            .http_status_as_error(false)
            .build()
            .into();
        Ok(agent.head(&url).call().map(|r| r.status().as_u16() < 500).unwrap_or(false))
    })
    .await
}

#[tauri::command]
pub fn open_web_app(window: WebviewWindow, state: State<'_, AppState>) -> R<()> {
    window
        .navigate(state.web_url.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_offline_shell(window: WebviewWindow, state: State<'_, AppState>) -> R<()> {
    let url = state
        .shell_url
        .lock()
        .unwrap()
        .clone()
        .ok_or("offline page unavailable")?;
    window.navigate(url).map_err(|e| e.to_string())
}

// ───────────────────────────── file picking ─────────────────────────────

const MEDIA_EXT: &[&str] = &[
    "mp4", "mov", "m4v", "mkv", "webm", "avi", "mts", "m4a", "mp3", "wav", "aac", "flac", "ogg", "opus",
];

#[tauri::command]
pub async fn pick_media(app: AppHandle, state: State<'_, AppState>) -> R<Option<String>> {
    let picked = blocking(move || {
        Ok(app
            .dialog()
            .file()
            .add_filter("Video or audio", MEDIA_EXT)
            .blocking_pick_file())
    })
    .await?;
    let Some(fp) = picked else { return Ok(None) };
    let path = fp
        .into_path()
        .map_err(|_| "This file location isn't supported yet (content URI).".to_string())?;
    let canon = std::fs::canonicalize(&path).map_err(|e| e.to_string())?;
    state.inputs.lock().unwrap().insert(canon.clone());
    Ok(Some(canon.display().to_string()))
}

#[tauri::command]
pub async fn pick_export_path(
    app: AppHandle,
    state: State<'_, AppState>,
    suggested_name: Option<String>,
    extension: Option<String>,
) -> R<Option<String>> {
    let ext = extension.unwrap_or_else(|| "mp4".into());
    if !ext.chars().all(|c| c.is_ascii_alphanumeric()) || ext.len() > 5 {
        return Err("unsupported extension".into());
    }
    let name = suggested_name.unwrap_or_else(|| format!("{}-export.{ext}", config::PRODUCT_NAME));
    let picked = blocking(move || {
        Ok(app
            .dialog()
            .file()
            .set_file_name(&name)
            .add_filter(ext.to_uppercase(), &[ext.as_str()])
            .blocking_save_file())
    })
    .await?;
    let Some(fp) = picked else { return Ok(None) };
    let path = fp
        .into_path()
        .map_err(|_| "This save location isn't supported yet (content URI).".to_string())?;
    let canon = canonical_target(&path).ok_or("invalid save location")?;
    state.outputs.lock().unwrap().insert(canon.clone());
    Ok(Some(canon.display().to_string()))
}

/// Write captions/text to a path the user chose with `pick_export_path` (max 50 MB).
#[tauri::command]
pub fn save_text(state: State<'_, AppState>, path: String, contents: String) -> R<()> {
    if contents.len() > 50 * 1024 * 1024 {
        return Err("text too large".into());
    }
    let p = require_output(&state, Path::new(&path))?;
    std::fs::write(&p, contents).map_err(|e| e.to_string())
}

// ───────────────────────────── probe ─────────────────────────────

#[tauri::command]
pub async fn probe_media(
    state: State<'_, AppState>,
    path: String,
) -> R<vaakya_render::media::MediaInfo> {
    ffmpeg_path_supported()?;
    let p = require_input(&state, &path)?;
    blocking(move || vaakya_render::media::inspect(&p).map_err(|e| e.to_string())).await
}

// ───────────────────────────── models ─────────────────────────────

#[tauri::command]
pub fn list_models(state: State<'_, AppState>) -> Vec<models::ModelStatus> {
    models::status(&state.models_dir)
}

#[tauri::command]
pub async fn download_model(app: AppHandle, state: State<'_, AppState>, id: String) -> R<String> {
    let spec = models::spec(&id).ok_or_else(|| format!("unknown model {id:?}"))?;
    let flag = {
        let mut d = state.downloads.lock().unwrap();
        if d.contains_key(&id) {
            return Err("That model is already downloading.".into());
        }
        let f = Arc::new(AtomicBool::new(false));
        d.insert(id.clone(), f.clone());
        f
    };
    let dir = state.models_dir.clone();
    let emitter = app.clone();
    let res = blocking(move || {
        models::download(spec, &dir, &flag, |p| {
            let _ = emitter.emit("model-progress", p);
        })
        .map(|p| p.display().to_string())
    })
    .await;
    state.downloads.lock().unwrap().remove(&id);
    res
}

#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>, id: String) -> bool {
    match state.downloads.lock().unwrap().get(&id) {
        Some(f) => {
            f.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

#[tauri::command]
pub fn delete_model(state: State<'_, AppState>, id: String) -> R<()> {
    let spec = models::spec(&id).ok_or_else(|| format!("unknown model {id:?}"))?;
    #[cfg(feature = "local-asr")]
    {
        let mut cache = state.asr.lock().unwrap();
        if cache.as_ref().map(|(m, _)| m == &id).unwrap_or(false) {
            *cache = None;
        }
    }
    match std::fs::remove_file(state.models_dir.join(spec.file)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

// ───────────────────────────── transcription ─────────────────────────────

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct TranscribeOpts {
    /// Model id from `list_models` (default "base").
    pub model: Option<String>,
    /// ISO 639-1; None = auto-detect.
    pub language: Option<String>,
    /// Also return Roman-script words (Hinglish-style) using the engine transliterator.
    pub roman: bool,
    pub translate: bool,
    pub threads: Option<i32>,
    pub prompt: Option<String>,
    pub segment: Option<SegmentParams>,
}

#[derive(Serialize)]
pub struct TranscribeResult {
    model: String,
    transcript: Transcript,
    cues: Vec<Cue>,
    srt: String,
    vtt: String,
    elapsed_secs: f64,
}

#[cfg(feature = "local-asr")]
fn asr_for(state: &AppState, model_id: &str) -> R<Arc<vaakya_asr::WhisperAsr>> {
    let mut cache = state.asr.lock().unwrap();
    if let Some((id, a)) = cache.as_ref() {
        if id == model_id {
            return Ok(a.clone());
        }
    }
    let spec = models::spec(model_id).ok_or_else(|| format!("unknown model {model_id:?}"))?;
    let path = state.models_dir.join(spec.file);
    if !path.exists() {
        return Err(format!("Download the {} model first.", spec.label));
    }
    let a = Arc::new(vaakya_asr::WhisperAsr::load(&path).map_err(|e| e.to_string())?);
    *cache = Some((model_id.to_string(), a.clone()));
    Ok(a)
}

#[cfg_attr(not(feature = "local-asr"), allow(dead_code))]
fn finish(model: String, mut t: Transcript, o: &TranscribeOpts, t0: std::time::Instant) -> TranscribeResult {
    if o.roman {
        if let Some(lang) = vaakya_core::translit::Lang::from_code(&t.language) {
            let ro = vaakya_core::translit::RomanOptions::default();
            t.words = segment::map_text(&t.words, |w| vaakya_core::translit::romanize(w, lang, &ro));
        }
    }
    let params = o.segment.clone().unwrap_or_default();
    let cues = segment::segment(&t.words, &params);
    TranscribeResult {
        model,
        srt: export::to_srt(&cues),
        vtt: export::to_vtt(&cues, Some(&t.words)),
        cues,
        transcript: t,
        elapsed_secs: t0.elapsed().as_secs_f64(),
    }
}

#[cfg(feature = "local-asr")]
fn run_asr(asr: &vaakya_asr::WhisperAsr, pcm: &[f32], o: &TranscribeOpts) -> R<Transcript> {
    use vaakya_asr::{Asr, AsrOptions};
    let threads = o.threads.unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|n| n.get() as i32)
            .unwrap_or(2)
    });
    asr.transcribe(
        pcm,
        &AsrOptions {
            language: o.language.clone(),
            translate: o.translate,
            threads,
            prompt: o.prompt.clone(),
            roman: false,
        },
    )
    .map_err(|e| e.to_string())
}

#[cfg_attr(not(feature = "local-asr"), allow(dead_code))]
fn load_pcm(path: &Path) -> R<Vec<f32>> {
    let is_wav = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("wav"))
        .unwrap_or(false);
    if is_wav {
        // No ffmpeg needed for 16 kHz WAV (works on iOS too).
        if let Ok((s, rate)) = vaakya_core::audio::read_wav(path) {
            if rate == vaakya_core::config::SAMPLE_RATE {
                return Ok(s);
            }
        }
    }
    ffmpeg_path_supported()?;
    vaakya_core::audio::decode_to_pcm(path).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn transcribe_local(
    state: State<'_, AppState>,
    path: String,
    opts: Option<TranscribeOpts>,
) -> R<TranscribeResult> {
    let o = opts.unwrap_or_default();
    let p = require_input(&state, &path)?;
    #[cfg(feature = "local-asr")]
    {
        let model = o.model.clone().unwrap_or_else(|| "base".into());
        let asr = asr_for(&state, &model)?;
        blocking(move || {
            let t0 = std::time::Instant::now();
            let pcm = load_pcm(&p)?;
            let t = run_asr(&asr, &pcm, &o)?;
            Ok(finish(model, t, &o, t0))
        })
        .await
    }
    #[cfg(not(feature = "local-asr"))]
    {
        let _ = (p, o);
        Err("This build has no on-device transcription (feature local-asr is off).".into())
    }
}

/// Binary IPC: body = little-endian f32 samples, 16 kHz mono. Options in the `x-vaakya-opts`
/// header as JSON (same shape as `TranscribeOpts`). Lets the page decode audio itself (WebAudio)
/// so no ffmpeg is needed — the iOS/Android path.
#[tauri::command]
pub async fn transcribe_pcm(
    state: State<'_, AppState>,
    request: tauri::ipc::Request<'_>,
) -> R<TranscribeResult> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("send the audio as raw f32 bytes (ArrayBuffer/Uint8Array)".into());
    };
    if bytes.len() % 4 != 0 {
        return Err("PCM byte length must be a multiple of 4".into());
    }
    let o: TranscribeOpts = match request.headers().get("x-vaakya-opts") {
        Some(h) => serde_json::from_slice(h.as_bytes()).map_err(|e| format!("bad options: {e}"))?,
        None => TranscribeOpts::default(),
    };
    let pcm: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    #[cfg(feature = "local-asr")]
    {
        let model = o.model.clone().unwrap_or_else(|| "base".into());
        let asr = asr_for(&state, &model)?;
        blocking(move || {
            let t0 = std::time::Instant::now();
            let t = run_asr(&asr, &pcm, &o)?;
            Ok(finish(model, t, &o, t0))
        })
        .await
    }
    #[cfg(not(feature = "local-asr"))]
    {
        let _ = (state, pcm, o);
        Err("This build has no on-device transcription (feature local-asr is off).".into())
    }
}

// ───────────────────────────── export ─────────────────────────────

#[derive(Serialize)]
pub struct ExportResult {
    report: vaakya_render::RenderReport,
    plan: String,
    limits: vaakya_render::Entitlements,
    /// Why a plan token was not honoured (export then used Free limits).
    token_note: Option<String>,
}

/// `request` is a `vaakya_render::RenderRequest` (same JSON the engine server takes). `input` must
/// be a path from `pick_media` (or null for captions-only from words), `output_path` one from
/// `pick_export_path`. `entitlements` in the request are ignored: limits come from the verified
/// plan token (`entitlementToken`), else Free.
#[tauri::command]
pub async fn export_local(
    state: State<'_, AppState>,
    request: serde_json::Value,
    entitlement_token: Option<String>,
) -> R<ExportResult> {
    ffmpeg_path_supported()?;
    let mut req: vaakya_render::RenderRequest =
        serde_json::from_value(request).map_err(|e| format!("bad export request: {e}"))?;
    if let Some(input) = req.input.as_ref() {
        req.input = Some(require_input(&state, &input.display().to_string())?);
    }
    req.output_path = require_output(&state, &req.output_path)?;
    let granted = entitlements::grant(
        entitlement_token.as_deref(),
        config::ENTITLEMENT_PUBKEY_HEX,
        config::PLAN_LIMITS_JSON,
    );
    req.entitlements = granted.entitlements;
    blocking(move || {
        let db = vaakya_render::FontDb::open_default().map_err(|e| e.to_string())?;
        let report = vaakya_render::render(&db, &req).map_err(|e| e.to_string())?;
        Ok(ExportResult {
            report,
            plan: granted.plan,
            limits: granted.entitlements,
            token_note: granted.note,
        })
    })
    .await
}
