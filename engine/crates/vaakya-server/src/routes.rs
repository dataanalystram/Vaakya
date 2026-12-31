//! HTTP API.

use crate::jobs::{now_unix, Job, JobRequest, JobStatus, JobStore};
use crate::pipeline;
use crate::render_api::{self, RenderJob, RenderStatus, RenderStore};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path as AxPath, Query, Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use vaakya_asr::Asr;
use vaakya_core::export::{self, AssOptions, Format};
use vaakya_core::metering::Ledger;
use vaakya_core::segment::{self, Cue, SegmentParams};
use vaakya_core::translit::{self, Lang, RomanOptions};
use vaakya_core::trim::{self, TrimParams, TrimPlan};
use vaakya_core::{config, Word};

#[derive(Debug, Clone)]
pub struct Config {
    pub data_dir: PathBuf,
    pub media_root: PathBuf,
    pub token: String,
    pub threads: i32,
    pub max_upload_bytes: usize,
    /// Refuse plain Bearer auth; only HMAC-signed requests (production).
    pub require_signed: bool,
    /// Limits for `media_url` downloads and `upload_url` PUTs (see remote.rs).
    pub fetch: crate::remote::FetchConfig,
}

/// Set by the auth layer on every /v1 request: true when it carried a valid HMAC signature.
/// Requests that make the engine fetch or PUT a URL must be signed (bearer is not enough).
#[derive(Debug, Clone, Copy)]
pub struct Signed(pub bool);

pub(crate) fn remote_needs_signature() -> Response {
    err(
        StatusCode::FORBIDDEN,
        "media_url / upload_url requests must be HMAC-signed (x-vaakya-ts / x-vaakya-sig)",
    )
}

pub struct AppState {
    pub cfg: Config,
    pub asr: Arc<dyn Asr>,
    pub jobs: Mutex<HashMap<String, Job>>,
    pub store: JobStore,
    pub ledger: Ledger,
    pub tx: mpsc::UnboundedSender<String>,
    /// Caption style engine: font pack (None if not installed), render jobs, thumbnail cache.
    pub fonts: Option<Arc<vaakya_render::FontDb>>,
    pub renders: Mutex<HashMap<String, RenderJob>>,
    pub render_store: RenderStore,
    pub render_tx: mpsc::UnboundedSender<String>,
    pub thumbs: Mutex<HashMap<String, Vec<u8>>>,
}

type St = Arc<AppState>;

fn err(code: StatusCode, msg: impl Into<String>) -> Response {
    (code, Json(json!({ "error": msg.into() }))).into_response()
}

impl AppState {
    /// Build state, reload persisted jobs, re-queue unfinished ones and start
    /// one worker. Returns the shared state.
    pub fn start(cfg: Config, asr: Arc<dyn Asr>) -> std::io::Result<St> {
        std::fs::create_dir_all(&cfg.media_root)?;
        crate::remote::clean_fetch_dir(&cfg.media_root);
        let store = JobStore::open(&cfg.data_dir.join("jobs"))?;
        let ledger = Ledger::open(&cfg.data_dir.join("usage.jsonl"))?;
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        let mut map = HashMap::new();
        let mut requeue = vec![];
        for mut j in store.load_all()? {
            if matches!(j.status, JobStatus::Queued | JobStatus::Running) {
                j.status = JobStatus::Queued; // crash recovery
                store.save(&j)?;
                requeue.push(j.id.clone());
            }
            map.insert(j.id.clone(), j);
        }
        let render_store = RenderStore::open(&cfg.data_dir.join("renders"))?;
        let (render_tx, mut render_rx) = mpsc::unbounded_channel::<String>();
        let mut rmap = HashMap::new();
        let mut rrequeue = vec![];
        for mut j in render_store.load_all()? {
            if matches!(j.status, RenderStatus::Queued | RenderStatus::Running) {
                j.status = RenderStatus::Queued; // crash recovery
                render_store.save(&j)?;
                rrequeue.push(j.id.clone());
            }
            rmap.insert(j.id.clone(), j);
        }
        let st = Arc::new(AppState {
            cfg,
            asr,
            jobs: Mutex::new(map),
            store,
            ledger,
            tx,
            fonts: render_api::open_fonts(),
            renders: Mutex::new(rmap),
            render_store,
            render_tx,
            thumbs: Mutex::new(HashMap::new()),
        });
        for id in requeue {
            let _ = st.tx.send(id);
        }
        for id in rrequeue {
            let _ = st.render_tx.send(id);
        }
        let rw = st.clone();
        tokio::spawn(async move {
            while let Some(id) = render_rx.recv().await {
                let w2 = rw.clone();
                let _ = tokio::task::spawn_blocking(move || w2.process_render(&id)).await;
            }
        });
        let w = st.clone();
        tokio::spawn(async move {
            while let Some(id) = rx.recv().await {
                let w2 = w.clone();
                let _ = tokio::task::spawn_blocking(move || w2.process(&id)).await;
            }
        });
        Ok(st)
    }

    fn update(&self, id: &str, f: impl FnOnce(&mut Job)) -> Option<Job> {
        let mut jobs = self.jobs.lock().ok()?;
        let j = jobs.get_mut(id)?;
        f(j);
        j.updated_unix = now_unix();
        let snapshot = j.clone();
        drop(jobs);
        let _ = self.store.save(&snapshot);
        Some(snapshot)
    }

    fn process(&self, id: &str) {
        let Some(job) = self.update(id, |j| {
            j.status = JobStatus::Running;
            j.attempts += 1;
        }) else {
            return;
        };
        let r = &job.request;
        // `_fetched` keeps the downloaded temp file alive for the job and deletes it on return.
        let (media, _fetched) = match &r.media_url {
            Some(url) => {
                let cap = self.cfg.fetch.cap(r.media_max_bytes);
                let dir = crate::remote::fetch_dir(&self.cfg.media_root);
                match crate::remote::fetch(url, &dir, id, cap, &self.cfg.fetch) {
                    Ok(t) => {
                        let bytes = t.bytes;
                        self.update(id, |j| j.media_bytes = Some(bytes));
                        (t.path.clone(), Some(t))
                    }
                    Err(e) => {
                        self.update(id, |j| {
                            j.status = JobStatus::Failed;
                            j.error = Some(e.message);
                            j.error_code = Some(e.code.into());
                        });
                        return;
                    }
                }
            }
            None => match resolve_media(&self.cfg.media_root, &r.media_path) {
                Ok(p) => (p, None),
                Err(e) => {
                    self.update(id, |j| {
                        j.status = JobStatus::Failed;
                        j.error = Some(e);
                        j.error_code = Some("bad_media_path".into());
                    });
                    return;
                }
            },
        };
        let plan = crate::byok::plan(r, self.asr.clone());
        let rz = plan
            .llm_roman
            .as_ref()
            .map(|(l, _)| crate::byok::romanizer(l.as_ref()));
        let ext = pipeline::Ext {
            roman_direct: plan.roman_direct,
            romanizer: rz
                .as_ref()
                .zip(plan.llm_roman.as_ref())
                .map(|(f, (_, label))| (f as &pipeline::Romanizer, label.clone())),
        };
        let device = match r.device_transcript.as_ref() {
            Some(d) => match crate::byok::DeviceAsr::from_request(d, r.language.as_deref()) {
                Ok(a) => Some(a),
                Err(e) => {
                    self.update(id, |j| {
                        j.status = JobStatus::Failed;
                        j.error = Some(e);
                        j.error_code = Some("bad_device_transcript".into());
                    });
                    return;
                }
            },
            None => None,
        };
        let asr: &dyn vaakya_asr::Asr = match &device {
            Some(d) => d,
            None => &plan.asr,
        };
        let out = pipeline::run_with(
            asr,
            &media,
            id,
            &r.account,
            r.language.as_deref(),
            r.script,
            &r.roman,
            &r.segment,
            r.trim.as_ref(),
            &r.quota,
            self.cfg.threads,
            now_unix(),
            &ext,
        );
        let served = match &device {
            // the user's own key on their device: their provider bills them, never our pool
            Some(d) => vaakya_providers::chain::Served {
                by: d.label().to_string(),
                byok: true,
                needs_alignment: d.needs_alignment,
                ..Default::default()
            },
            None => plan.asr.served(),
        };
        match out {
            Ok(mut res) => {
                res.asr_provider = Some(served.by.clone());
                res.byok = served.byok;
                res.needs_alignment = served.needs_alignment;
                if served.needs_alignment {
                    res.warnings.push(format!(
                        "{} returned no per-word times; word timings are estimated and need alignment",
                        served.by
                    ));
                }
                for e in served.errors.iter().chain(plan.notes.iter()) {
                    res.warnings.push(format!("provider fallback: {e}"));
                }
                for u in res.usage.iter_mut() {
                    u.detail["asr"] = json!(served.by);
                    u.detail["byok"] = json!(served.byok);
                }
                for u in &res.usage {
                    let _ = self.ledger.record(u);
                }
                // Captions out: the transcript is kept even if the PUT fails (minutes are
                // already metered); the job is Done with error_code "upload_failed".
                let (upload, upload_err) = match r.upload_target() {
                    Some(t) => match self.upload_captions(id, r, &res, &t) {
                        Ok(u) => (Some(u), None),
                        Err(e) => (None, Some(e)),
                    },
                    None => (None, None),
                };
                self.update(id, |j| {
                    j.status = JobStatus::Done;
                    j.result = Some(res);
                    j.upload = upload;
                    j.error = upload_err.as_ref().map(|e| e.message.clone());
                    j.error_code = upload_err.map(|e| e.code.to_string());
                });
            }
            Err(e) => {
                let mut msg = e.to_string();
                if !plan.notes.is_empty() {
                    msg.push_str(&format!(" ({})", plan.notes.join("; ")));
                }
                self.update(id, |j| {
                    j.status = JobStatus::Failed;
                    j.error = Some(msg);
                    j.error_code = Some(e.code().into());
                });
            }
        }
    }
}

impl AppState {
    /// Write the chosen caption format to a temp file and PUT it.
    fn upload_captions(
        &self,
        id: &str,
        r: &JobRequest,
        res: &pipeline::JobResult,
        t: &crate::remote::UploadTarget,
    ) -> Result<crate::remote::UploadResult, crate::remote::RemoteError> {
        let fmt = r.upload_format.as_deref().unwrap_or("srt");
        let (ext, body): (&str, Vec<u8>) = match fmt {
            "srt" => ("srt", res.srt.clone().into_bytes()),
            "srt_roman" => (
                "srt",
                res.srt_roman.clone().unwrap_or_default().into_bytes(),
            ),
            "vtt" => ("vtt", res.vtt.clone().into_bytes()),
            "ass" => ("ass", res.ass.clone().into_bytes()),
            "txt" => (
                "txt",
                res.cues
                    .iter()
                    .map(|c| format!("{}\n", c.text().trim()))
                    .collect::<String>()
                    .into_bytes(),
            ),
            "json" => (
                "json",
                serde_json::to_vec(res).map_err(|e| crate::remote::RemoteError {
                    code: "upload_failed",
                    message: e.to_string(),
                })?,
            ),
            other => {
                return Err(crate::remote::RemoteError {
                    code: "upload_failed",
                    message: format!("unknown upload_format '{other}'"),
                })
            }
        };
        let dir = crate::remote::fetch_dir(&self.cfg.media_root);
        let path = dir.join(format!("{id}.out.{ext}"));
        let write = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, &body));
        if let Err(e) = write {
            return Err(crate::remote::RemoteError {
                code: "upload_failed",
                message: format!("could not stage captions: {e}"),
            });
        }
        let out = crate::remote::upload(t, &path, &self.cfg.fetch);
        let _ = std::fs::remove_file(&path);
        out
    }
}

/// Only paths inside the media root are accepted.
pub fn resolve_media(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let p = root
        .join(rel.trim_start_matches('/'))
        .canonicalize()
        .map_err(|_| format!("media not found: {rel}"))?;
    if !p.starts_with(&root) {
        return Err("media path escapes media root".into());
    }
    Ok(p)
}

async fn auth(State(st): State<St>, req: Request, next: Next) -> Response {
    // 1) HMAC-signed request (preferred; see sign.rs). 2) Bearer token unless signed-only mode.
    let ts = req
        .headers()
        .get("x-vaakya-ts")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    let sig = req
        .headers()
        .get("x-vaakya-sig")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    if let (Some(ts), Some(sig)) = (ts, sig) {
        let (parts, body) = req.into_parts();
        let bytes = match axum::body::to_bytes(body, st.cfg.max_upload_bytes).await {
            Ok(b) => b,
            Err(_) => return err(StatusCode::PAYLOAD_TOO_LARGE, "body too large"),
        };
        let pq = parts
            .uri
            .path_and_query()
            .map(|p| p.as_str().to_string())
            .unwrap_or_else(|| parts.uri.path().to_string());
        if !crate::sign::verify(
            &st.cfg.token,
            ts,
            &sig,
            parts.method.as_str(),
            &pq,
            &bytes,
            now_unix(),
        ) {
            return err(StatusCode::UNAUTHORIZED, "bad or expired request signature");
        }
        let mut req = Request::from_parts(parts, axum::body::Body::from(bytes));
        req.extensions_mut().insert(Signed(true));
        return next.run(req).await;
    }
    let ok = !st.cfg.require_signed
        && req
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .is_some_and(|t| {
                !st.cfg.token.is_empty() && constant_eq(t.as_bytes(), st.cfg.token.as_bytes())
            });
    if !ok {
        return err(StatusCode::UNAUTHORIZED, "missing or bad credentials");
    }
    let mut req = req;
    req.extensions_mut().insert(Signed(false));
    next.run(req).await
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// The ffmpeg on PATH, checked once: `{version, ok}`. ok = major >= 7; the timeline export crashes on
/// ffmpeg 6.1 (Ubuntu 24.04's package) and the engine image ships 8.1.
pub fn ffmpeg_version() -> Value {
    static V: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let line = std::process::Command::new("ffmpeg")
            .arg("-version")
            .output()
            .ok()
            .and_then(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .map(str::to_string)
            })
            .unwrap_or_default();
        let ver = line
            .split_whitespace()
            .nth(2)
            .unwrap_or("")
            .trim_start_matches('n')
            .to_string();
        let major: u32 = ver
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|m| m.parse().ok())
            .unwrap_or(0);
        json!({ "version": ver, "ok": major >= 7 })
    })
    .clone()
}

async fn health(State(st): State<St>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "product": config::PRODUCT_NAME,
        "engine_version": env!("CARGO_PKG_VERSION"),
        "asr": st.asr.name(),
        "ffmpeg": ffmpeg_version(),
        "languages_roman": Lang::ALL.iter().map(|l| l.code()).collect::<Vec<_>>(),
    }))
}

async fn upload(State(st): State<St>, headers: HeaderMap, body: Bytes) -> Response {
    if body.is_empty() {
        return err(StatusCode::BAD_REQUEST, "empty body");
    }
    let ext = headers
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .and_then(|n| {
            Path::new(n)
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
        })
        .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "bin".into());
    let rel = format!("uploads/{}.{ext}", uuid::Uuid::new_v4());
    let path = st.cfg.media_root.join(&rel);
    if let Some(d) = path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(d).await {
            return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
        }
    }
    match tokio::fs::write(&path, &body).await {
        Ok(()) => Json(json!({ "media_path": rel, "bytes": body.len() })).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn create_job(
    State(st): State<St>,
    Extension(signed): Extension<Signed>,
    Json(req): Json<JobRequest>,
) -> Response {
    if req.uses_remote() && !signed.0 {
        return remote_needs_signature();
    }
    match &req.media_url {
        Some(url) => {
            if !req.media_path.is_empty() {
                return err(
                    StatusCode::BAD_REQUEST,
                    "send media_path or media_url, not both",
                );
            }
            if let Err(e) = crate::remote::check_url(url, st.cfg.fetch.allow_private) {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": e.message, "code": e.code })),
                )
                    .into_response();
            }
        }
        None => {
            if let Err(e) = resolve_media(&st.cfg.media_root, &req.media_path) {
                return err(StatusCode::BAD_REQUEST, e);
            }
        }
    }
    if let Some(u) = &req.upload_url {
        if let Err(e) = crate::remote::check_url(u, st.cfg.fetch.allow_private) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("upload_url: {}", e.message), "code": e.code })),
            )
                .into_response();
        }
    }
    if let Some(key) = &req.idempotency_key {
        if let Ok(jobs) = st.jobs.lock() {
            if let Some(j) = jobs
                .values()
                .find(|j| j.request.idempotency_key.as_deref() == Some(key))
            {
                return (
                    StatusCode::OK,
                    Json(json!({ "id": j.id, "status": j.status, "deduplicated": true })),
                )
                    .into_response();
            }
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    let job = Job {
        id: id.clone(),
        status: JobStatus::Queued,
        request: req,
        result: None,
        error: None,
        error_code: None,
        attempts: 0,
        upload: None,
        media_bytes: None,
        created_unix: now_unix(),
        updated_unix: now_unix(),
    };
    if let Err(e) = st.store.save(&job) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    if let Ok(mut jobs) = st.jobs.lock() {
        jobs.insert(id.clone(), job);
    }
    let _ = st.tx.send(id.clone());
    (
        StatusCode::ACCEPTED,
        Json(json!({ "id": id, "status": "queued" })),
    )
        .into_response()
}

async fn get_job(State(st): State<St>, AxPath(id): AxPath<String>) -> Response {
    let j = st.jobs.lock().ok().and_then(|m| m.get(&id).cloned());
    match j {
        Some(j) => Json(j).into_response(),
        None => err(StatusCode::NOT_FOUND, "no such job"),
    }
}

#[derive(Deserialize)]
struct RomanizeReq {
    text: String,
    lang: String,
    #[serde(default)]
    options: RomanOptions,
}

async fn romanize(Json(r): Json<RomanizeReq>) -> Response {
    match Lang::from_code(&r.lang) {
        Some(l) => {
            Json(json!({ "text": translit::romanize(&r.text, l, &r.options) })).into_response()
        }
        None => err(
            StatusCode::BAD_REQUEST,
            "unsupported language for romanization",
        ),
    }
}

#[derive(Deserialize)]
struct SegmentReq {
    words: Vec<Word>,
    #[serde(default)]
    params: SegmentParams,
}

async fn segment_words(Json(r): Json<SegmentReq>) -> Json<Vec<Cue>> {
    Json(segment::segment(&r.words, &r.params))
}

#[derive(Deserialize)]
struct ExportReq {
    words: Vec<Word>,
    #[serde(default)]
    cues: Option<Vec<Cue>>,
    format: String,
    #[serde(default)]
    params: SegmentParams,
    #[serde(default)]
    ass: AssOptions,
    /// Preset id or full style: ASS export then carries the style (font, colours, stroke, karaoke colour).
    #[serde(default)]
    preset: Option<String>,
    #[serde(default)]
    style: Option<vaakya_render::StyleSpec>,
}

async fn export_words(Json(r): Json<ExportReq>) -> Response {
    let cues = r
        .cues
        .clone()
        .unwrap_or_else(|| segment::segment(&r.words, &r.params));
    if r.format.eq_ignore_ascii_case("txt") {
        // plain transcript: one caption per line
        let content: String = cues
            .iter()
            .map(|c| format!("{}\n", c.text().trim()))
            .collect();
        return Json(json!({ "format": "txt", "content": content })).into_response();
    }
    let Some(fmt) = Format::parse(&r.format) else {
        return err(
            StatusCode::BAD_REQUEST,
            "format must be srt|vtt|ass|json|txt",
        );
    };
    let content = match fmt {
        Format::Srt => export::to_srt(&cues),
        Format::Vtt => export::to_vtt(&cues, Some(&r.words)),
        Format::Ass => {
            let style = r
                .style
                .clone()
                .or_else(|| r.preset.as_deref().and_then(vaakya_render::presets::get));
            match style {
                Some(s) => vaakya_render::ass::to_styled_ass(
                    &cues,
                    &r.words,
                    &s,
                    r.ass.width,
                    r.ass.height,
                ),
                None => export::to_ass(&cues, Some(&r.words), &r.ass),
            }
        }
        Format::Json => export::to_json(&cues, &r.words),
    };
    Json(json!({ "format": fmt.extension(), "content": content })).into_response()
}

#[derive(Deserialize)]
struct TrimReq {
    words: Vec<Word>,
    duration: f64,
    #[serde(default)]
    lang: Option<String>,
    #[serde(default)]
    params: TrimParams,
}

async fn trim_plan(Json(r): Json<TrimReq>) -> Json<TrimPlan> {
    let l = r.lang.as_deref().and_then(Lang::from_code);
    Json(trim::plan(&r.words, r.duration, None, l, &r.params))
}

#[derive(Deserialize)]
struct ToggleReq {
    plan: TrimPlan,
    id: u32,
    active: bool,
}

async fn trim_toggle(Json(mut r): Json<ToggleReq>) -> Response {
    if !r.plan.set_active(r.id, r.active) {
        return err(StatusCode::NOT_FOUND, "no such cut");
    }
    Json(json!({
        "plan": r.plan,
        "output_duration": r.plan.output_duration(),
        "keep_segments": r.plan.keep_segments(),
    }))
    .into_response()
}

async fn usage(State(st): State<St>, Query(q): Query<HashMap<String, String>>) -> Response {
    match st.ledger.records() {
        Ok(v) => {
            let v: Vec<_> = v
                .into_iter()
                .filter(|r| q.get("account").is_none_or(|a| &r.account == a))
                .collect();
            Json(v).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

pub fn router(st: St) -> Router {
    let limit = st.cfg.max_upload_bytes;
    let v1 = Router::new()
        .route("/v1/media", post(upload))
        .route("/v1/jobs", post(create_job))
        .route("/v1/jobs/{id}", get(get_job))
        .route("/v1/romanize", post(romanize))
        .route("/v1/segment", post(segment_words))
        .route("/v1/export", post(export_words))
        .route("/v1/trim/plan", post(trim_plan))
        .route("/v1/trim/toggle", post(trim_toggle))
        .route("/v1/usage", get(usage))
        .route("/v1/routing/resolve", post(crate::byok::resolve))
        .route("/v1/text", post(crate::byok::text))
        .route("/v1/styles", get(render_api::list_styles))
        .route("/v1/styles/{id}", get(render_api::style_thumb))
        .route("/v1/fonts", get(render_api::list_fonts))
        .route("/v1/fonts/user", post(render_api::upload_user_font))
        .route("/v1/preview", post(render_api::preview))
        .route("/v1/renders", post(render_api::create_render))
        .route("/v1/timeline/renders", post(render_api::create_render))
        .route("/v1/probe", post(render_api::probe_media))
        .route("/v1/renders/{id}", get(render_api::get_render))
        .route("/v1/renders/{id}/file", get(render_api::render_file))
        .layer(middleware::from_fn_with_state(st.clone(), auth))
        .layer(DefaultBodyLimit::max(limit));
    Router::new()
        .route("/health", get(health))
        .merge(v1)
        .with_state(st)
}
