//! ffmpeg pipeline: probe the source, compute the output frame (aspect × plan resolution), optionally
//! apply Auto Trim, then stream our RGBA caption frames into ffmpeg (`overlay` for burn-in, or encode
//! the caption layer alone on a colour / with alpha).

use crate::behind;
use crate::color::Rgba;
use crate::fonts::FontDb;
use crate::layout::{layout_cue, CueLayout, Frame};
use crate::raster::{draw_cue, draw_watermark, WordOverride};
use crate::spec::StyleSpec;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tiny_skia::Pixmap;
use vaakya_core::segment::{segment, Cue, SegmentParams};
use vaakya_core::trim::TrimPlan;
use vaakya_core::Word;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Aspect {
    #[default]
    #[serde(rename = "9:16")]
    Vertical,
    #[serde(rename = "1:1")]
    Square,
    #[serde(rename = "4:5")]
    Portrait,
    #[serde(rename = "16:9")]
    Landscape,
    #[serde(rename = "original")]
    Original,
}

impl Aspect {
    /// (w, h) ratio; None = follow source.
    pub fn ratio(self) -> Option<(u32, u32)> {
        match self {
            Aspect::Vertical => Some((9, 16)),
            Aspect::Square => Some((1, 1)),
            Aspect::Portrait => Some((4, 5)),
            Aspect::Landscape => Some((16, 9)),
            Aspect::Original => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fit {
    /// Whole source visible, padded with the background colour.
    #[default]
    Contain,
    /// Fill the frame, cropping the source.
    Cover,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Output {
    /// Captions burned into the (trimmed, reframed) video. MP4 H.264 + AAC.
    Mp4,
    /// Captions only, on a solid colour (keeps audio). MP4.
    CaptionsOnColor { color: Rgba },
    /// Captions only with alpha: ProRes 4444 MOV (editors) .
    AlphaMov,
    /// Captions only with alpha: VP9 WebM (web).
    AlphaWebm,
}

impl Output {
    pub fn extension(&self) -> &'static str {
        match self {
            Output::Mp4 | Output::CaptionsOnColor { .. } => "mp4",
            Output::AlphaMov => "mov",
            Output::AlphaWebm => "webm",
        }
    }
}

/// Plan limits passed by Payload with every render (the engine enforces them).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Entitlements {
    /// Max short side: 720, 1080 or 2160.
    pub max_height: u32,
    pub max_fps: u32,
    pub watermark: bool,
}

impl Default for Entitlements {
    fn default() -> Self {
        Self {
            max_height: 1080,
            max_fps: 30,
            watermark: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RenderRequest {
    /// Source media (video or audio). None = captions-only outputs from words alone (needs `duration`).
    pub input: Option<PathBuf>,
    pub output_path: PathBuf,
    pub words: Vec<Word>,
    /// Pre-built cues (from the editor). None = segment `words` with `segment`.
    pub cues: Option<Vec<Cue>>,
    pub segment: SegmentParams,
    /// Preset id (used when `style` is None).
    pub preset: Option<String>,
    pub style: Option<StyleSpec>,
    /// JSON merge patch over the preset/style (text styling panel).
    pub overrides: Option<serde_json::Value>,
    pub word_overrides: Vec<WordOverride>,
    pub aspect: Aspect,
    pub fit: Fit,
    pub background: Rgba,
    /// Requested short side (720/1080/2160); clamped to entitlements.
    pub resolution: u32,
    pub fps: u32,
    pub output: Output,
    /// Caption delay in milliseconds (positive = later).
    pub delay_ms: i32,
    /// Auto Trim plan to apply before captioning (active cuts are removed; words are retimed).
    pub trim: Option<TrimPlan>,
    pub entitlements: Entitlements,
    /// Only used when `input` is None.
    pub duration: Option<f64>,
    /// Captions behind the speaker: hide caption pixels where a person is in front (MP4 burn-in with video only).
    /// Needs the `matte` feature and a MODNet model (`matte_model`, else env `VAAKYA_MATTE_MODEL`).
    pub behind_subject: bool,
    pub matte_model: Option<PathBuf>,
    /// Run the matte on every Nth captioned frame and reuse it in between (1 = every frame). Default 2.
    pub matte_every: u32,
}

impl Default for RenderRequest {
    fn default() -> Self {
        Self {
            input: None,
            output_path: PathBuf::from("out.mp4"),
            words: vec![],
            cues: None,
            segment: SegmentParams::default(),
            preset: Some("plain-speak".into()),
            style: None,
            overrides: None,
            word_overrides: vec![],
            aspect: Aspect::Vertical,
            fit: Fit::Contain,
            background: Rgba::rgb(0x10, 0x10, 0x12),
            resolution: 1080,
            fps: 30,
            output: Output::Mp4,
            delay_ms: 0,
            trim: None,
            entitlements: Entitlements::default(),
            duration: None,
            behind_subject: false,
            matte_model: None,
            matte_every: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderReport {
    pub output_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration: f64,
    pub frames: u64,
    pub frames_drawn: u64,
    pub cues: usize,
    pub style_id: String,
    pub trimmed_secs: f64,
    pub tofu: bool,
    pub render_secs: f64,
    pub clamped: Vec<String>,
    /// Frames where the person matte ran (captions behind the speaker); 0 when off.
    #[serde(default)]
    pub frames_matted: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("bad request: {0}")]
    Bad(String),
    #[error("ffmpeg: {0}")]
    Ffmpeg(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Spec(#[from] crate::spec::SpecError),
    #[error(transparent)]
    Font(#[from] crate::fonts::FontError),
}

#[derive(Debug, Clone, Default)]
pub struct Probe {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
    pub has_video: bool,
    pub has_audio: bool,
}

pub fn probe(path: &Path) -> Result<Probe, RenderError> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
        ])
        .arg(path)
        .output()?;
    if !out.status.success() {
        return Err(RenderError::Ffmpeg(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| RenderError::Ffmpeg(e.to_string()))?;
    let mut p = Probe::default();
    for s in v["streams"].as_array().cloned().unwrap_or_default() {
        match s["codec_type"].as_str() {
            Some("video")
                if !p.has_video && s["disposition"]["attached_pic"].as_i64() != Some(1) =>
            {
                p.has_video = true;
                p.width = s["width"].as_u64().unwrap_or(0) as u32;
                p.height = s["height"].as_u64().unwrap_or(0) as u32;
                let fr = s["avg_frame_rate"]
                    .as_str()
                    .or(s["r_frame_rate"].as_str())
                    .unwrap_or("30/1");
                let mut it = fr.split('/');
                let (n, d) = (
                    it.next()
                        .and_then(|x| x.parse::<f64>().ok())
                        .unwrap_or(30.0),
                    it.next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0),
                );
                p.fps = if d > 0.0 && n > 0.0 { n / d } else { 30.0 };
                // honour display rotation (phone footage)
                let rot = s["side_data_list"]
                    .as_array()
                    .and_then(|l| l.iter().find_map(|d| d["rotation"].as_i64()))
                    .or_else(|| s["tags"]["rotate"].as_str().and_then(|r| r.parse().ok()))
                    .unwrap_or(0);
                if rot.abs() == 90 || rot.abs() == 270 {
                    std::mem::swap(&mut p.width, &mut p.height);
                }
            }
            Some("audio") => p.has_audio = true,
            _ => {}
        }
    }
    p.duration = v["format"]["duration"]
        .as_str()
        .and_then(|d| d.parse().ok())
        .unwrap_or(0.0);
    Ok(p)
}

fn even(x: f64) -> u32 {
    let v = x.round() as u32;
    (v + 1) & !1
}

/// Output frame size: aspect ratio with the short side = resolution.
pub fn frame_size(aspect: Aspect, src: Option<(u32, u32)>, short: u32) -> (u32, u32) {
    let (rw, rh) = match aspect.ratio() {
        Some(r) => r,
        None => match src {
            Some((w, h)) if w > 0 && h > 0 => (w, h),
            _ => (9, 16),
        },
    };
    let s = short as f64;
    if rw <= rh {
        (even(s), even(s * rh as f64 / rw as f64))
    } else {
        (even(s * rw as f64 / rh as f64), even(s))
    }
}

pub struct Prepared {
    pub style: StyleSpec,
    pub layouts: Vec<CueLayout>,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub tofu: bool,
}

/// Resolve the style: preset/explicit spec + overrides.
pub fn resolve_style(req: &RenderRequest) -> Result<StyleSpec, RenderError> {
    let base = match (&req.style, &req.preset) {
        (Some(s), _) => s.clone(),
        (None, Some(id)) => crate::presets::get(id)
            .ok_or_else(|| RenderError::Bad(format!("unknown preset {id}")))?,
        (None, None) => crate::presets::get("plain-speak").expect("default preset"),
    };
    let s = match &req.overrides {
        Some(p) => base.with_overrides(p)?,
        None => base,
    };
    s.validate()?;
    Ok(s)
}

/// Shift words by the caption delay, never before 0.
pub fn apply_delay(words: &[Word], delay_ms: i32) -> Vec<Word> {
    let d = delay_ms as f64 / 1000.0;
    words
        .iter()
        .map(|w| Word {
            start: (w.start + d).max(0.0),
            end: (w.end + d).max(0.0),
            ..w.clone()
        })
        .collect()
}

/// Build cue layouts for every caption.
pub fn prepare(
    db: &FontDb,
    style: &StyleSpec,
    words: &[Word],
    cues: &[Cue],
    width: u32,
    height: u32,
    fps: u32,
) -> Prepared {
    let chain = db.chain(
        &style.font.family,
        &style.font.fallback,
        style.font.weight,
        style.font.italic,
    );
    let frame = Frame { width, height };
    let layouts: Vec<CueLayout> = cues
        .iter()
        .map(|c| layout_cue(c, words, style, &chain, frame))
        .collect();
    let tofu = layouts.iter().any(|l| l.tofu);
    Prepared {
        style: style.clone(),
        layouts,
        width,
        height,
        fps,
        tofu,
    }
}

/// Draw everything visible at `t` into `pm` (cleared first). Returns whether anything was drawn.
pub fn draw_frame(pm: &mut Pixmap, prep: &Prepared, t: f64, overrides: &[WordOverride]) -> bool {
    pm.fill(tiny_skia::Color::TRANSPARENT);
    let mut any = false;
    for l in &prep.layouts {
        if t >= l.start && t < l.end && draw_cue(pm, &prep.style, l, t, overrides).is_some() {
            any = true;
        }
    }
    any
}

/// Straight-alpha RGBA bytes from a premultiplied pixmap.
pub fn demultiply_into(pm: &Pixmap, out: &mut [u8]) {
    for (px, o) in pm
        .pixels()
        .iter()
        .zip(out.as_chunks_mut::<4>().0.iter_mut())
    {
        if px.alpha() == 0 {
            o.copy_from_slice(&[0, 0, 0, 0]);
        } else {
            let c = px.demultiply();
            o.copy_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
    }
}

fn ff_color(c: Rgba) -> String {
    format!("0x{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

/// Full render.
pub fn render(db: &FontDb, req: &RenderRequest) -> Result<RenderReport, RenderError> {
    let t0 = std::time::Instant::now();
    let mut clamped = vec![];
    let style = resolve_style(req)?;
    let ent = req.entitlements;
    let mut res = req.resolution.max(240);
    if res > ent.max_height {
        clamped.push(format!(
            "resolution {} → {} (plan limit)",
            res, ent.max_height
        ));
        res = ent.max_height;
    }
    let mut fps = req.fps.clamp(1, 120);
    if fps > ent.max_fps {
        clamped.push(format!("fps {} → {} (plan limit)", fps, ent.max_fps));
        fps = ent.max_fps;
    }
    let tmp = tempdir_in(req.output_path.parent().unwrap_or(Path::new(".")))?;

    // 1. source + optional Auto Trim
    let mut words = req.words.clone();
    let mut trimmed_secs = 0.0;
    let mut src: Option<(PathBuf, Probe)> = match &req.input {
        Some(p) => Some((p.clone(), probe(p)?)),
        None => None,
    };
    if let (Some(plan), Some((path, pr))) = (&req.trim, &src) {
        if plan.cuts.iter().any(|c| c.active) {
            let out = tmp.join(if pr.has_video {
                "trimmed.mp4"
            } else {
                "trimmed.m4a"
            });
            plan.render(path, &out, pr.has_video)
                .map_err(|e| RenderError::Ffmpeg(format!("trim: {e}")))?;
            words = plan.retime_words(&words);
            trimmed_secs = plan.removed_secs();
            let p2 = probe(&out)?;
            src = Some((out, p2));
        }
    }
    let duration = match &src {
        Some((_, p)) => p.duration,
        None => req
            .duration
            .or_else(|| {
                words
                    .iter()
                    .map(|w| w.end)
                    .fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))))
            })
            .ok_or_else(|| RenderError::Bad("duration unknown".into()))?,
    };
    if duration <= 0.0 {
        return Err(RenderError::Bad("empty media".into()));
    }
    words = apply_delay(&words, req.delay_ms);

    // 2. cues
    let cues: Vec<Cue> = match (&req.cues, req.trim.is_some() || req.delay_ms != 0) {
        (Some(c), false) => c.clone(),
        _ => {
            let mut sp = req.segment.clone();
            if sp.max_words.is_none() {
                sp.max_words = style.max_words;
            }
            segment(&words, &sp)
        }
    };

    // 3. frame geometry
    let src_dims = src
        .as_ref()
        .filter(|(_, p)| p.has_video)
        .map(|(_, p)| (p.width, p.height));
    let (w, h) = frame_size(req.aspect, src_dims, res);
    let prep = prepare(db, &style, &words, &cues, w, h, fps);
    let wm_chain = if ent.watermark {
        db.chain("Inter", &[], 600, false)
    } else {
        vec![]
    };

    // 4. ffmpeg
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-nostdin", "-v", "error", "-y"]);
    let mut audio_map: Option<String> = None;
    let pipe_idx: usize;
    let mut filter = String::new();
    let alpha = matches!(req.output, Output::AlphaMov | Output::AlphaWebm);
    match (&req.output, &src) {
        (Output::Mp4, Some((path, pr))) => {
            cmd.arg("-i").arg(path);
            if pr.has_audio {
                audio_map = Some("0:a:0".into());
            }
            if pr.has_video {
                let fit = fit_filter(req.fit, w, h, req.background);
                filter.push_str(&format!(
                    "[0:v]{fit},setsar=1,fps={fps},format=yuv420p[base];"
                ));
                pipe_idx = 1;
            } else {
                cmd.args(["-f", "lavfi", "-i"]).arg(format!(
                    "color=c={}:s={w}x{h}:r={fps}:d={duration:.3}",
                    ff_color(req.background)
                ));
                filter.push_str("[1:v]format=yuv420p[base];");
                pipe_idx = 2;
            }
        }
        (Output::Mp4, None) => {
            return Err(RenderError::Bad("mp4 burn-in needs input media".into()))
        }
        (Output::CaptionsOnColor { color }, s) => {
            let mut idx = 0;
            if let Some((path, pr)) = s {
                cmd.arg("-i").arg(path);
                if pr.has_audio {
                    audio_map = Some("0:a:0".into());
                }
                idx = 1;
            }
            cmd.args(["-f", "lavfi", "-i"]).arg(format!(
                "color=c={}:s={w}x{h}:r={fps}:d={duration:.3}",
                ff_color(*color)
            ));
            filter.push_str(&format!("[{idx}:v]format=yuv420p[base];"));
            pipe_idx = idx + 1;
        }
        (Output::AlphaMov | Output::AlphaWebm, s) => {
            let mut idx = 0;
            if let Some((path, pr)) = s {
                cmd.arg("-i").arg(path);
                if pr.has_audio {
                    audio_map = Some("0:a:0".into());
                }
                idx = 1;
            }
            pipe_idx = idx;
        }
    }
    cmd.args([
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &format!("{w}x{h}"),
        "-framerate",
        &fps.to_string(),
        "-i",
        "pipe:0",
    ]);
    if alpha {
        let pf = if matches!(req.output, Output::AlphaMov) {
            "yuva444p10le"
        } else {
            "yuva420p"
        };
        filter.push_str(&format!("[{pipe_idx}:v]format={pf}[v]"));
    } else {
        filter.push_str(&format!(
            "[base][{pipe_idx}:v]overlay=0:0:format=auto:eof_action=pass,format=yuv420p[v]"
        ));
    }
    cmd.args(["-filter_complex", &filter, "-map", "[v]"]);
    if let Some(a) = &audio_map {
        cmd.args(["-map", a]);
    }
    match req.output {
        Output::Mp4 | Output::CaptionsOnColor { .. } => {
            cmd.args([
                "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p",
            ]);
            if audio_map.is_some() {
                cmd.args(["-c:a", "aac", "-b:a", "160k"]);
            }
            cmd.args(["-movflags", "+faststart"]);
        }
        Output::AlphaMov => {
            cmd.args(["-c:v", "prores_ks", "-profile:v", "4444", "-vendor", "apl0"]);
            if audio_map.is_some() {
                cmd.args(["-c:a", "pcm_s16le"]);
            }
        }
        Output::AlphaWebm => {
            cmd.args([
                "-c:v",
                "libvpx-vp9",
                "-b:v",
                "0",
                "-crf",
                "32",
                "-deadline",
                "realtime",
                "-cpu-used",
                "8",
                "-auto-alt-ref",
                "0",
            ]);
            if audio_map.is_some() {
                cmd.args(["-c:a", "libopus"]);
            }
        }
    }
    cmd.args(["-r", &fps.to_string(), "-t", &format!("{duration:.3}")]);
    let part = req
        .output_path
        .with_extension(format!("part.{}", req.output.extension()));
    cmd.arg(&part);
    let log_path = tmp.join("ffmpeg.log");
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&log_path)?);
    let mut child = cmd.spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| RenderError::Ffmpeg("no stdin".into()))?;

    let frames = (duration * fps as f64).ceil() as u64;
    let mut behind = match (&req.output, &src) {
        (Output::Mp4, Some((path, pr))) if req.behind_subject && pr.has_video => {
            Some(behind::Behind::start(req, path, w, h, fps, duration)?)
        }
        _ => None,
    };
    let mut pm = Pixmap::new(w, h).ok_or_else(|| RenderError::Bad("frame too large".into()))?;
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let mut drawn = 0u64;
    let mut prev_blank = false;
    let mut write_err: Option<std::io::Error> = None;
    for i in 0..frames {
        let t = i as f64 / fps as f64;
        let any = draw_frame(&mut pm, &prep, t, &req.word_overrides);
        if ent.watermark {
            draw_watermark(&mut pm, &wm_chain);
        }
        let person = match behind.as_mut() {
            Some(b) => b.next_frame(any)?,
            None => None,
        };
        if any || ent.watermark {
            demultiply_into(&pm, &mut buf);
            if let Some(a) = person {
                behind::mask_straight(&mut buf, a);
            }
            drawn += 1;
            prev_blank = false;
        } else if !prev_blank {
            buf.iter_mut().for_each(|b| *b = 0);
            prev_blank = true;
        }
        if let Err(e) = stdin.write_all(&buf) {
            write_err = Some(e);
            break;
        }
    }
    drop(stdin);
    let matted = behind.as_ref().map(|b| b.matted).unwrap_or(0);
    #[allow(clippy::drop_non_drop)]
    drop(behind); // stops the matte decoder before waiting on the encoder
    let status = child.wait()?;
    let log = std::fs::read_to_string(&log_path).unwrap_or_default();
    if !status.success() || write_err.is_some() {
        let _ = std::fs::remove_file(&part);
        return Err(RenderError::Ffmpeg(format!(
            "{}{}",
            log.trim(),
            write_err
                .map(|e| format!(" (pipe: {e})"))
                .unwrap_or_default()
        )));
    }
    std::fs::rename(&part, &req.output_path)?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(RenderReport {
        output_path: req.output_path.clone(),
        width: w,
        height: h,
        fps,
        duration,
        frames,
        frames_drawn: drawn,
        cues: prep.layouts.len(),
        style_id: style.id.clone(),
        trimmed_secs,
        tofu: prep.tofu,
        render_secs: t0.elapsed().as_secs_f64(),
        clamped,
        frames_matted: matted,
    })
}

#[cfg(feature = "matte")]
pub(crate) fn fit_filter_pub(fit: Fit, w: u32, h: u32, bg: Rgba) -> String {
    fit_filter(fit, w, h, bg)
}

fn fit_filter(fit: Fit, w: u32, h: u32, bg: Rgba) -> String {
    match fit {
        Fit::Contain => format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color={}",
            ff_color(bg)
        ),
        Fit::Cover => format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}"),
    }
}

fn tempdir_in(parent: &Path) -> std::io::Result<PathBuf> {
    let d = parent.join(format!(".render-{}-{}", std::process::id(), nanos()));
    std::fs::create_dir_all(&d)?;
    Ok(d)
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// Render one still (PNG) of a style — gallery thumbnails and the editor's instant preview.
#[allow(clippy::too_many_arguments)]
pub fn still_png(
    db: &FontDb,
    style: &StyleSpec,
    words: &[Word],
    t: f64,
    width: u32,
    height: u32,
    background: Option<Rgba>,
    segment_params: &SegmentParams,
) -> Result<Vec<u8>, RenderError> {
    let mut sp = segment_params.clone();
    if sp.max_words.is_none() {
        sp.max_words = style.max_words;
    }
    let cues = segment(words, &sp);
    let prep = prepare(db, style, words, &cues, width, height, 30);
    let mut pm = Pixmap::new(width, height).ok_or_else(|| RenderError::Bad("size".into()))?;
    draw_frame(&mut pm, &prep, t, &[]);
    if let Some(bg) = background {
        let mut out = Pixmap::new(width, height).ok_or_else(|| RenderError::Bad("size".into()))?;
        out.fill(bg.to_skia());
        out.draw_pixmap(
            0,
            0,
            pm.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
        pm = out;
    }
    pm.encode_png().map_err(|e| RenderError::Bad(e.to_string()))
}
