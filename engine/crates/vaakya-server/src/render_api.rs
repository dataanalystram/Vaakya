//! Style catalogue, font catalogue, still previews and crash-safe render jobs (burn-in / captions-only).

use crate::jobs::now_unix;
use crate::routes::{remote_needs_signature, resolve_media, AppState, Signed};
use axum::body::Body;
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vaakya_core::segment::{Cue, SegmentParams};
use vaakya_core::trim::TrimPlan;
use vaakya_core::Word;
use vaakya_render::media;
use vaakya_render::raster::WordOverride;
use vaakya_render::timeline::{
    render_timeline, ExportSettings, Timeline, TimelineReport, TimelineRequest,
};
use vaakya_render::video::{self, Aspect, Entitlements, Fit, Output, RenderReport, RenderRequest};
use vaakya_render::{presets, FontDb, Rgba, StyleSpec};

type St = Arc<AppState>;

fn err(code: StatusCode, msg: impl Into<String>) -> Response {
    (code, Json(json!({ "error": msg.into() }))).into_response()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RenderStatus {
    Queued,
    Running,
    Done,
    Failed,
}

/// What Payload sends: a render request without server paths.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderJobRequest {
    pub account: String,
    /// Media under the media root; None = captions-only from words.
    #[serde(default)]
    pub media_path: Option<String>,
    #[serde(default)]
    pub words: Vec<Word>,
    /// Multi-track editor export: clip `src` paths are relative to the media root.
    #[serde(default)]
    pub timeline: Option<Timeline>,
    #[serde(default)]
    pub export: Option<ExportSettings>,
    #[serde(default)]
    pub cues: Option<Vec<Cue>>,
    #[serde(default)]
    pub segment: SegmentParams,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub style: Option<StyleSpec>,
    #[serde(default)]
    pub overrides: Option<Value>,
    #[serde(default)]
    pub word_overrides: Vec<WordOverride>,
    #[serde(default)]
    pub aspect: Aspect,
    #[serde(default)]
    pub fit: Fit,
    #[serde(default = "default_bg")]
    pub background: Rgba,
    #[serde(default = "default_res")]
    pub resolution: u32,
    #[serde(default = "default_fps")]
    pub fps: u32,
    #[serde(default = "default_output")]
    pub output: Output,
    #[serde(default)]
    pub delay_ms: i32,
    #[serde(default)]
    pub trim: Option<TrimPlan>,
    pub entitlements: Entitlements,
    #[serde(default)]
    pub duration: Option<f64>,
    /// Captions behind the speaker (MP4 burn-in; engine built with the `matte` feature, model in
    /// VAAKYA_MATTE_MODEL). Ignored with a warning by engines without it.
    #[serde(default)]
    pub behind_subject: bool,
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// Remote media instead of `media_path` (presigned R2 GET / app URL). Signed requests only.
    #[serde(default)]
    pub media_url: Option<String>,
    /// Byte cap from the user's plan for all downloads of this job (clamped by the operator).
    #[serde(default)]
    pub media_max_bytes: Option<u64>,
    /// Timeline export: clip `src` value → URL. Clips whose `src` is a key here are downloaded
    /// instead of being looked up under the media root.
    #[serde(default)]
    pub timeline_media: HashMap<String, String>,
    /// Presigned PUT URL for the rendered file. Signed requests only.
    #[serde(default)]
    pub upload_url: Option<String>,
    #[serde(default)]
    pub upload_key: Option<String>,
    #[serde(default)]
    pub upload_content_type: Option<String>,
}

impl RenderJobRequest {
    pub fn uses_remote(&self) -> bool {
        self.media_url.is_some() || self.upload_url.is_some() || !self.timeline_media.is_empty()
    }
    fn upload_target(&self) -> Option<crate::remote::UploadTarget> {
        self.upload_url
            .as_ref()
            .map(|u| crate::remote::UploadTarget {
                url: u.clone(),
                key: self.upload_key.clone(),
                content_type: self.upload_content_type.clone(),
            })
    }
    fn remote_urls(&self) -> HashMap<String, String> {
        let mut m = self.timeline_media.clone();
        if let Some(u) = &self.media_url {
            m.insert(MAIN_MEDIA.into(), u.clone());
        }
        m
    }
}

/// Key of `media_url` in the fetched-media map.
const MAIN_MEDIA: &str = "\u{0}media";

fn default_bg() -> Rgba {
    Rgba::rgb(0x10, 0x10, 0x12)
}
fn default_res() -> u32 {
    1080
}
fn default_fps() -> u32 {
    30
}
fn default_output() -> Output {
    Output::Mp4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderJob {
    pub id: String,
    pub status: RenderStatus,
    pub request: RenderJobRequest,
    pub report: Option<RenderReport>,
    #[serde(default)]
    pub timeline_report: Option<TimelineReport>,
    pub file: Option<String>,
    pub error: Option<String>,
    pub attempts: u32,
    /// Machine-readable failure (`media_fetch_failed`, `upload_failed`, ...); None for older jobs.
    #[serde(default)]
    pub error_code: Option<String>,
    /// Where the rendered file was PUT (`upload_url` jobs).
    #[serde(default)]
    pub upload: Option<crate::remote::UploadResult>,
    /// Bytes downloaded for this job (`media_url` / `timeline_media`).
    #[serde(default)]
    pub media_bytes: Option<u64>,
    pub created_unix: u64,
    pub updated_unix: u64,
}

/// One JSON file per render job, temp → fsync → rename (same rule as transcription jobs).
pub struct RenderStore {
    pub dir: PathBuf,
}

impl RenderStore {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }
    pub fn save(&self, j: &RenderJob) -> std::io::Result<()> {
        let tmp = self.dir.join(format!(".{}.tmp", j.id));
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(j).map_err(std::io::Error::other)?,
        )?;
        std::fs::File::open(&tmp)?.sync_all()?;
        std::fs::rename(&tmp, self.dir.join(format!("{}.json", j.id)))
    }
    pub fn load_all(&self) -> std::io::Result<Vec<RenderJob>> {
        let mut v = vec![];
        for e in std::fs::read_dir(&self.dir)? {
            let p = e?.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Ok(Ok(j)) =
                    std::fs::read(&p).map(|b| serde_json::from_slice::<RenderJob>(&b))
                {
                    v.push(j);
                }
            }
        }
        v.sort_by_key(|j| j.created_unix);
        Ok(v)
    }
}

impl AppState {
    fn update_render(&self, id: &str, f: impl FnOnce(&mut RenderJob)) -> Option<RenderJob> {
        let mut m = self.renders.lock().ok()?;
        let j = m.get_mut(id)?;
        f(j);
        j.updated_unix = now_unix();
        let snap = j.clone();
        drop(m);
        let _ = self.render_store.save(&snap);
        Some(snap)
    }

    /// Worker body for one render job (blocking).
    pub fn process_render(&self, id: &str) {
        let Some(job) = self.update_render(id, |j| {
            j.status = RenderStatus::Running;
            j.attempts += 1;
        }) else {
            return;
        };
        let r = job.request;
        // Remote inputs: downloaded up front, deleted when `fetched` drops (end of this fn).
        let urls = r.remote_urls();
        let fetched = if urls.is_empty() {
            HashMap::new()
        } else {
            let cap = self.cfg.fetch.cap(r.media_max_bytes);
            let dir = crate::remote::fetch_dir(&self.cfg.media_root);
            match crate::remote::fetch_all(&urls, &dir, id, cap, &self.cfg.fetch) {
                Ok(m) => {
                    let total: u64 = m.values().map(|t| t.bytes).sum();
                    self.update_render(id, |j| j.media_bytes = Some(total));
                    m
                }
                Err(e) => {
                    self.update_render(id, |j| {
                        j.status = RenderStatus::Failed;
                        j.error = Some(e.message);
                        j.error_code = Some(e.code.into());
                    });
                    return;
                }
            }
        };
        let paths: HashMap<String, PathBuf> = fetched
            .iter()
            .map(|(k, t)| (k.clone(), t.path.clone()))
            .collect();
        if let Some(tl) = r.timeline.clone() {
            let result = (|| -> Result<(TimelineReport, String), String> {
                let fonts = self.fonts.as_ref().ok_or("font pack not installed")?;
                let tl = resolve_timeline(&self.cfg.media_root, tl, &paths)?;
                let export = r.export.clone().unwrap_or_default();
                let file = format!("{id}.{}", export.extension());
                let out = self.render_store.dir.join(&file);
                let req = TimelineRequest {
                    timeline: tl,
                    export,
                    entitlements: r.entitlements,
                };
                let rep = render_timeline(fonts, &req, &out).map_err(|e| e.to_string())?;
                Ok((rep, file))
            })();
            match result {
                Ok((rep, file)) => {
                    let up = self.upload_render(&r, &file);
                    self.update_render(id, |j| {
                        j.status = RenderStatus::Done;
                        j.timeline_report = Some(rep);
                        j.file = Some(file);
                        j.set_upload(up);
                    });
                }
                Err(e) => {
                    self.update_render(id, |j| {
                        j.status = RenderStatus::Failed;
                        j.error = Some(e);
                        j.error_code = Some("render_failed".into());
                    });
                }
            }
            drop(fetched);
            return;
        }
        let result = (|| -> Result<(RenderReport, String), String> {
            let fonts = self.fonts.as_ref().ok_or("font pack not installed")?;
            let input = match (paths.get(MAIN_MEDIA), &r.media_path) {
                (Some(p), _) => Some(p.clone()),
                (None, Some(m)) => Some(resolve_media(&self.cfg.media_root, m)?),
                (None, None) => None,
            };
            let file = format!("{id}.{}", r.output.extension());
            let out = self.render_store.dir.join(&file);
            let req = RenderRequest {
                input,
                output_path: out,
                words: r.words.clone(),
                cues: r.cues.clone(),
                segment: r.segment.clone(),
                preset: r.preset.clone(),
                style: r.style.clone(),
                overrides: r.overrides.clone(),
                word_overrides: r.word_overrides.clone(),
                aspect: r.aspect,
                fit: r.fit,
                background: r.background,
                resolution: r.resolution,
                fps: r.fps,
                output: r.output.clone(),
                delay_ms: r.delay_ms,
                trim: r.trim.clone(),
                entitlements: r.entitlements,
                duration: r.duration,
                behind_subject: r.behind_subject,
                ..RenderRequest::default()
            };
            let rep = video::render(fonts, &req).map_err(|e| e.to_string())?;
            Ok((rep, file))
        })();
        match result {
            Ok((rep, file)) => {
                let up = self.upload_render(&r, &file);
                self.update_render(id, |j| {
                    j.status = RenderStatus::Done;
                    j.report = Some(rep);
                    j.file = Some(file);
                    j.set_upload(up);
                });
            }
            Err(e) => {
                self.update_render(id, |j| {
                    j.status = RenderStatus::Failed;
                    j.error = Some(e);
                    j.error_code = Some("render_failed".into());
                });
            }
        }
        drop(fetched);
    }

    /// PUT the finished file if the request asked for it. The local copy stays (GET …/file).
    fn upload_render(
        &self,
        r: &RenderJobRequest,
        file: &str,
    ) -> Option<Result<crate::remote::UploadResult, crate::remote::RemoteError>> {
        let t = r.upload_target()?;
        Some(crate::remote::upload(
            &t,
            &self.render_store.dir.join(file),
            &self.cfg.fetch,
        ))
    }
}

impl RenderJob {
    /// Done; with `error_code = "upload_failed"` when the PUT failed (the file is still served).
    fn set_upload(
        &mut self,
        up: Option<Result<crate::remote::UploadResult, crate::remote::RemoteError>>,
    ) {
        self.error = None;
        self.error_code = None;
        match up {
            Some(Ok(u)) => self.upload = Some(u),
            Some(Err(e)) => {
                self.error = Some(e.message);
                self.error_code = Some(e.code.into());
            }
            None => {}
        }
    }
}

/// Map every clip `src` to a checked absolute path: a downloaded file when `src` is a key of
/// `fetched` (`timeline_media`), else a path relative to the media root.
pub fn resolve_timeline(
    root: &Path,
    mut tl: Timeline,
    fetched: &HashMap<String, PathBuf>,
) -> Result<Timeline, String> {
    for t in tl.tracks.iter_mut() {
        for c in t.clips.iter_mut() {
            if let Some(src) = &c.src {
                let key = src.to_string_lossy().to_string();
                c.src = Some(match fetched.get(&key) {
                    Some(p) => p.clone(),
                    None => resolve_media(root, &key)?,
                });
            }
        }
    }
    Ok(tl)
}

#[derive(Debug, Deserialize)]
pub struct ProbeReq {
    #[serde(default)]
    pub media_path: String,
    /// Remote file to probe (downloaded to a temp file, probed, deleted). Signed requests only.
    #[serde(default)]
    pub media_url: Option<String>,
    #[serde(default)]
    pub media_max_bytes: Option<u64>,
}

/// Inspect an uploaded file (codec, rotation, VFR, HDR, length); 422 with a readable reason if unusable.
pub async fn probe_media(
    State(st): State<St>,
    Extension(signed): Extension<Signed>,
    Json(r): Json<ProbeReq>,
) -> Response {
    if let Some(url) = r.media_url.clone() {
        if !signed.0 {
            return remote_needs_signature();
        }
        let st2 = st.clone();
        let out = tokio::task::spawn_blocking(move || {
            let cap = st2.cfg.fetch.cap(r.media_max_bytes);
            let dir = crate::remote::fetch_dir(&st2.cfg.media_root);
            let stem = format!("probe-{}", uuid::Uuid::new_v4());
            let t = crate::remote::fetch(&url, &dir, &stem, cap, &st2.cfg.fetch)?;
            Ok::<_, crate::remote::RemoteError>(media::inspect(&t.path))
        })
        .await;
        return match out {
            Ok(Ok(Ok(info))) => Json(info).into_response(),
            Ok(Ok(Err(e))) => err(
                StatusCode::UNPROCESSABLE_ENTITY,
                e.to_string()
                    .trim_start_matches("bad request: ")
                    .to_string(),
            ),
            Ok(Err(e)) => remote_err(&e),
            Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        };
    }
    let path = match resolve_media(&st.cfg.media_root, &r.media_path) {
        Ok(p) => p,
        Err(e) => return err(StatusCode::BAD_REQUEST, e),
    };
    match tokio::task::spawn_blocking(move || media::inspect(&path)).await {
        Ok(Ok(info)) => Json(info).into_response(),
        Ok(Err(e)) => err(
            StatusCode::UNPROCESSABLE_ENTITY,
            e.to_string()
                .trim_start_matches("bad request: ")
                .to_string(),
        ),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// 400/413/422/502 with `{error, code}` for a remote-media failure.
fn remote_err(e: &crate::remote::RemoteError) -> Response {
    let code = match e.code {
        "media_url_invalid" | "media_url_blocked" => StatusCode::BAD_REQUEST,
        "media_too_large" => StatusCode::PAYLOAD_TOO_LARGE,
        "media_bad_type" => StatusCode::UNPROCESSABLE_ENTITY,
        "media_fetch_timeout" => StatusCode::GATEWAY_TIMEOUT,
        _ => StatusCode::BAD_GATEWAY,
    };
    (code, Json(json!({"error": e.message, "code": e.code}))).into_response()
}

pub async fn create_render(
    State(st): State<St>,
    Extension(signed): Extension<Signed>,
    Json(req): Json<RenderJobRequest>,
) -> Response {
    if req.uses_remote() && !signed.0 {
        return remote_needs_signature();
    }
    if req.media_url.is_some() && req.media_path.is_some() {
        return err(
            StatusCode::BAD_REQUEST,
            "send media_path or media_url, not both",
        );
    }
    for u in req.remote_urls().values().chain(req.upload_url.iter()) {
        if let Err(e) = crate::remote::check_url(u, st.cfg.fetch.allow_private) {
            return remote_err(&e);
        }
    }
    let has_media = req.media_path.is_some() || req.media_url.is_some();
    if let Some(tl) = &req.timeline {
        // placeholders for clips that will be downloaded, so only local clips are path-checked
        let remote: HashMap<String, PathBuf> = req
            .timeline_media
            .keys()
            .map(|k| (k.clone(), PathBuf::from(k)))
            .collect();
        if let Err(e) = resolve_timeline(&st.cfg.media_root, tl.clone(), &remote) {
            return err(StatusCode::BAD_REQUEST, e);
        }
        if let Err(e) = req.export.clone().unwrap_or_default().validate() {
            return err(StatusCode::BAD_REQUEST, e.to_string());
        }
    } else if let Some(m) = &req.media_path {
        if let Err(e) = resolve_media(&st.cfg.media_root, m) {
            return err(StatusCode::BAD_REQUEST, e);
        }
    } else if !has_media && req.duration.is_none() && req.words.is_empty() {
        return err(
            StatusCode::BAD_REQUEST,
            "media_path, media_url or words/duration required",
        );
    }
    if req.timeline.is_none() && matches!(req.output, Output::Mp4) && !has_media {
        return err(
            StatusCode::BAD_REQUEST,
            "mp4 burn-in needs media_path or media_url",
        );
    }
    if req.timeline.is_none() {
        if let Err(e) = video::resolve_style(&RenderRequest {
            preset: req.preset.clone(),
            style: req.style.clone(),
            overrides: req.overrides.clone(),
            ..RenderRequest::default()
        }) {
            return err(StatusCode::BAD_REQUEST, e.to_string());
        }
    }
    if let Some(key) = &req.idempotency_key {
        if let Ok(m) = st.renders.lock() {
            if let Some(j) = m
                .values()
                .find(|j| j.request.idempotency_key.as_deref() == Some(key))
            {
                return Json(json!({"id": j.id, "status": j.status, "deduplicated": true}))
                    .into_response();
            }
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    let job = RenderJob {
        id: id.clone(),
        status: RenderStatus::Queued,
        request: req,
        report: None,
        timeline_report: None,
        file: None,
        error: None,
        attempts: 0,
        error_code: None,
        upload: None,
        media_bytes: None,
        created_unix: now_unix(),
        updated_unix: now_unix(),
    };
    if let Err(e) = st.render_store.save(&job) {
        return err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    if let Ok(mut m) = st.renders.lock() {
        m.insert(id.clone(), job);
    }
    let _ = st.render_tx.send(id.clone());
    (
        StatusCode::ACCEPTED,
        Json(json!({"id": id, "status": "queued"})),
    )
        .into_response()
}

pub async fn get_render(State(st): State<St>, AxPath(id): AxPath<String>) -> Response {
    match st.renders.lock().ok().and_then(|m| m.get(&id).cloned()) {
        Some(j) => Json(j).into_response(),
        None => err(StatusCode::NOT_FOUND, "no such render"),
    }
}

pub async fn render_file(State(st): State<St>, AxPath(id): AxPath<String>) -> Response {
    let Some(j) = st.renders.lock().ok().and_then(|m| m.get(&id).cloned()) else {
        return err(StatusCode::NOT_FOUND, "no such render");
    };
    let Some(file) = j.file else {
        return err(StatusCode::CONFLICT, "render not finished");
    };
    let path = st.render_store.dir.join(&file);
    let ct = match path.extension().and_then(|e| e.to_str()) {
        Some("mov") => "video/quicktime",
        Some("webm") => "video/webm",
        Some("m4a") => "audio/mp4",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        _ => "video/mp4",
    };
    match tokio::fs::read(&path).await {
        Ok(b) => (
            [
                (header::CONTENT_TYPE, ct.to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{file}\""),
                ),
            ],
            Body::from(b),
        )
            .into_response(),
        Err(e) => err(StatusCode::GONE, e.to_string()),
    }
}

pub async fn list_styles(Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let cards = vaakya_render::style_cards(q.get("q").map(String::as_str).unwrap_or(""));
    let groups: Vec<Value> = vaakya_render::Group::ALL
        .iter()
        .map(|g| json!({"id": g, "label": g.label(), "count": cards.iter().filter(|c| c.group == *g).count()}))
        .collect();
    Json(json!({"count": cards.len(), "groups": groups, "styles": cards}))
}

pub async fn list_fonts(
    State(st): State<St>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(db) = st.fonts.as_ref() else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "font pack not installed");
    };
    let hits = db.search(
        q.get("q").map(String::as_str).unwrap_or(""),
        q.get("script").map(String::as_str),
    );
    let limit = q
        .get("limit")
        .and_then(|l| l.parse::<usize>().ok())
        .unwrap_or(300)
        .clamp(1, 3000);
    let matched = hits.len();
    let list: Vec<Value> = hits
        .iter()
        .take(limit)
        .map(|f| {
            json!({"id": f.id, "family": f.family, "group": f.group, "category": f.category, "scripts": f.scripts,
                   "licence": f.licence, "variable": f.variable, "weights": f.weight_range, "on_demand": FontDb::is_on_demand(f),
                   "files": f.files.iter().map(|x| json!({"file": x.file, "weight": x.weight, "style": x.style})).collect::<Vec<_>>()})
        })
        .collect();
    Json(
        json!({"count": list.len(), "matched": matched, "total": db.families.len(), "fonts": list}),
    )
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct PreviewReq {
    #[serde(default)]
    pub words: Vec<Word>,
    #[serde(default)]
    pub segment: SegmentParams,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub style: Option<StyleSpec>,
    #[serde(default)]
    pub overrides: Option<Value>,
    #[serde(default)]
    pub t: f64,
    #[serde(default = "pw")]
    pub width: u32,
    #[serde(default = "ph")]
    pub height: u32,
    #[serde(default)]
    pub background: Option<Rgba>,
    #[serde(default)]
    pub delay_ms: i32,
}
fn pw() -> u32 {
    360
}
fn ph() -> u32 {
    640
}

fn sample_words() -> Vec<Word> {
    let mut t = 0.1;
    presets::SAMPLE_WORDS
        .iter()
        .map(|w| {
            let wd = Word::new(w, t, t + 0.32);
            t += 0.36;
            wd
        })
        .collect()
}

pub async fn preview(State(st): State<St>, Json(r): Json<PreviewReq>) -> Response {
    let Some(_) = st.fonts.as_ref() else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "font pack not installed");
    };
    if r.width * r.height > 2160 * 3840 || r.width < 16 || r.height < 16 {
        return err(StatusCode::BAD_REQUEST, "bad preview size");
    }
    let style = match video::resolve_style(&RenderRequest {
        preset: r.preset.clone(),
        style: r.style.clone(),
        overrides: r.overrides.clone(),
        ..RenderRequest::default()
    }) {
        Ok(s) => s,
        Err(e) => return err(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let words = if r.words.is_empty() {
        sample_words()
    } else {
        video::apply_delay(&r.words, r.delay_ms)
    };
    let st2 = st.clone();
    let out = tokio::task::spawn_blocking(move || {
        let db = st2.fonts.as_ref().expect("checked");
        video::still_png(
            db,
            &style,
            &words,
            r.t,
            r.width,
            r.height,
            r.background,
            &r.segment,
        )
    })
    .await;
    match out {
        Ok(Ok(png)) => ([(header::CONTENT_TYPE, "image/png")], Body::from(png)).into_response(),
        Ok(Err(e)) => err(StatusCode::BAD_REQUEST, e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Gallery thumbnail of a preset: sample sentence on a neutral frame, cached in memory.
pub async fn style_thumb(State(st): State<St>, AxPath(id): AxPath<String>) -> Response {
    let id = id.trim_end_matches(".png").to_string();
    if let Some(b) = st.thumbs.lock().ok().and_then(|m| m.get(&id).cloned()) {
        return (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=86400"),
            ],
            Body::from(b),
        )
            .into_response();
    }
    let Some(style) = presets::get(&id) else {
        return err(StatusCode::NOT_FOUND, "no such style");
    };
    if st.fonts.is_none() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "font pack not installed");
    }
    let st2 = st.clone();
    let out = tokio::task::spawn_blocking(move || {
        let db = st2.fonts.as_ref().expect("checked");
        let mut s = style;
        s.position.y = 0.5;
        // pick a moment where the second word is active so highlights show
        video::still_png(
            db,
            &s,
            &sample_words(),
            0.62,
            270,
            480,
            Some(Rgba::rgb(0x2A, 0x2C, 0x31)),
            &SegmentParams::default(),
        )
    })
    .await;
    match out {
        Ok(Ok(png)) => {
            if let Ok(mut m) = st.thumbs.lock() {
                m.insert(id, png.clone());
            }
            (
                [
                    (header::CONTENT_TYPE, "image/png"),
                    (header::CACHE_CONTROL, "public, max-age=86400"),
                ],
                Body::from(png),
            )
                .into_response()
        }
        Ok(Err(e)) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Load the font pack if present (engine still serves transcription without it).
pub fn open_fonts() -> Option<Arc<FontDb>> {
    match FontDb::open_default() {
        Ok(mut db) => {
            // Google Fonts library on demand (VAAKYA_FONT_FETCH=0 turns it off, e.g. offline installs)
            if std::env::var("VAAKYA_FONT_FETCH").as_deref() != Ok("0") {
                db.set_fetcher(Box::new(fetch_font));
            }
            Some(Arc::new(db))
        }
        Err(e) => {
            eprintln!("font pack unavailable: {e}");
            None
        }
    }
}

/// Download one catalogue font (pinned raw.githubusercontent.com/google/fonts URLs only; checked by FontDb).
fn fetch_font(url: &str) -> Result<Vec<u8>, String> {
    if !url.starts_with(vaakya_render::fonts::GOOGLE_FONTS_RAW) {
        return Err("font source not allowed".into());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(60)))
        .build()
        .into();
    let mut resp = agent.get(url).call().map_err(|e| e.to_string())?;
    resp.body_mut()
        .with_config()
        .limit(40 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())
}

/// Upload a user's brand font (raw TTF/OTF body). Returns `{id, family}`; renders use `id` as the font family.
pub async fn upload_user_font(State(st): State<St>, body: axum::body::Bytes) -> Response {
    let Some(db) = st.fonts.clone() else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "font pack not installed");
    };
    let data = body.to_vec();
    match tokio::task::spawn_blocking(move || db.add_user_font(data)).await {
        Ok(Ok((id, family))) => Json(json!({"id": id, "family": family})).into_response(),
        Ok(Err(e)) => err(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
