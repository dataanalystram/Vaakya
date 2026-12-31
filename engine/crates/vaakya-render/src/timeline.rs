//! Multi-track timeline renderer (editor export).
//!
//! Lanes: `video` (sequential clips: trim in/out, speed, volume, fades, colour filter, transitions),
//! `audio` and `music` (placed clips: trim, speed, volume, fades; music is ducked under speech),
//! `text` (overlays with basic keyframes: opacity / x / y / scale), `caption` (word-timed captions in
//! any style preset, drawn by our own rasterizer as an alpha layer and composited). One ffmpeg
//! filter graph does the rest, then the export matrix encodes it:
//! 720p/1080p/1440p/2160p · 24/30/60 fps (clamped to plan) · quality presets or a bitrate ·
//! MP4 (H.264 / H.265) · MOV (ProRes 422 HQ or H.264) · WebM (VP9 + Opus) · audio-only M4A/MP3/WAV.
//! HDR sources are tone-mapped to BT.709, rotation follows display metadata, VFR becomes CFR.

use crate::color::Rgba;
use crate::fonts::{FontDb, Script};
use crate::media::{inspect, MediaInfo};
use crate::video::{
    self, frame_size, Aspect, Entitlements, Fit, Output, RenderError, RenderRequest,
};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use vaakya_core::segment::SegmentParams;
use vaakya_core::Word;

fn one() -> f64 {
    1.0
}
fn d_res() -> u32 {
    1080
}
fn d_fps() -> u32 {
    30
}
fn d_bg() -> Rgba {
    Rgba::rgb(0x14, 0x16, 0x1a)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackKind {
    Video,
    Audio,
    Music,
    Text,
    Caption,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Transition {
    /// ffmpeg xfade name: fade, dissolve, wipeleft, wiperight, slideup, slidedown, circleopen, zoomin, …
    pub kind: String,
    pub duration: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Adjust {
    #[serde(default)]
    pub brightness: f64,
    #[serde(default = "one")]
    pub contrast: f64,
    #[serde(default = "one")]
    pub saturation: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Keyframe {
    /// Seconds from the clip's start.
    pub t: f64,
    #[serde(default)]
    pub opacity: Option<f64>,
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub scale: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextStyle {
    pub text: String,
    #[serde(default)]
    pub font: Option<String>,
    /// Font size as a fraction of the frame height.
    #[serde(default = "d_size")]
    pub size: f64,
    #[serde(default = "d_white")]
    pub color: Rgba,
    #[serde(default)]
    pub outline: f64,
    #[serde(default)]
    pub box_color: Option<Rgba>,
    /// Centre position, 0..1.
    #[serde(default = "d_half")]
    pub x: f64,
    #[serde(default = "d_y")]
    pub y: f64,
}
fn d_size() -> f64 {
    0.05
}
fn d_white() -> Rgba {
    Rgba::WHITE
}
fn d_half() -> f64 {
    0.5
}
fn d_y() -> f64 {
    0.2
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Clip {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub src: Option<PathBuf>,
    /// Source in/out (seconds).
    #[serde(default, rename = "in")]
    pub src_in: f64,
    #[serde(default)]
    pub out: Option<f64>,
    /// Timeline position (audio/music/text); video clips are laid end to end.
    #[serde(default)]
    pub start: f64,
    /// Text clips: timeline end.
    #[serde(default)]
    pub end: Option<f64>,
    #[serde(default = "one")]
    pub speed: f64,
    #[serde(default = "one")]
    pub volume: f64,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
    #[serde(default)]
    pub filter: Option<String>,
    #[serde(default)]
    pub adjust: Option<Adjust>,
    /// Transition from the previous video clip into this one.
    #[serde(default)]
    pub transition: Option<Transition>,
    #[serde(default)]
    pub fit: Option<Fit>,
    #[serde(default)]
    pub text: Option<TextStyle>,
    #[serde(default)]
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CaptionLane {
    pub words: Vec<Word>,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub overrides: Option<serde_json::Value>,
    #[serde(default)]
    pub segment: SegmentParams,
    #[serde(default)]
    pub delay_ms: i32,
    /// Captions behind the speaker (MP4 only; engine built with the `matte` feature). The timeline is
    /// rendered without captions first, then the captions are burned onto that video with the person in front.
    #[serde(default)]
    pub behind_subject: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub kind: TrackKind,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub clips: Vec<Clip>,
    #[serde(default)]
    pub caption: Option<CaptionLane>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ducking {
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Compression ratio applied to music while speech plays.
    #[serde(default = "d_ratio")]
    pub ratio: f64,
}
fn yes() -> bool {
    true
}
fn d_ratio() -> f64 {
    8.0
}
impl Default for Ducking {
    fn default() -> Self {
        Self {
            enabled: true,
            ratio: 8.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeline {
    #[serde(default)]
    pub aspect: Aspect,
    #[serde(default = "d_bg")]
    pub background: Rgba,
    #[serde(default)]
    pub duration: Option<f64>,
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub ducking: Ducking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    #[default]
    Mp4,
    Mov,
    Webm,
    M4a,
    Mp3,
    Wav,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    #[default]
    H264,
    H265,
    Prores,
    Vp9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Draft,
    #[default]
    Standard,
    High,
    Max,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSettings {
    #[serde(default)]
    pub container: Container,
    #[serde(default)]
    pub codec: VideoCodec,
    /// Short side: 720 / 1080 / 1440 / 2160 (clamped to the plan).
    #[serde(default = "d_res")]
    pub resolution: u32,
    #[serde(default = "d_fps")]
    pub fps: u32,
    #[serde(default)]
    pub quality: Quality,
    #[serde(default)]
    pub bitrate_kbps: Option<u32>,
    #[serde(default = "d_abr")]
    pub audio_kbps: u32,
}
fn d_abr() -> u32 {
    192
}
impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            container: Container::Mp4,
            codec: VideoCodec::H264,
            resolution: 1080,
            fps: 30,
            quality: Quality::Standard,
            bitrate_kbps: None,
            audio_kbps: 192,
        }
    }
}

impl ExportSettings {
    pub fn audio_only(&self) -> bool {
        matches!(
            self.container,
            Container::M4a | Container::Mp3 | Container::Wav
        )
    }
    pub fn extension(&self) -> &'static str {
        match self.container {
            Container::Mp4 => "mp4",
            Container::Mov => "mov",
            Container::Webm => "webm",
            Container::M4a => "m4a",
            Container::Mp3 => "mp3",
            Container::Wav => "wav",
        }
    }
    /// Container/codec combinations we support.
    pub fn validate(&self) -> Result<(), RenderError> {
        let ok = match self.container {
            Container::Mp4 => matches!(self.codec, VideoCodec::H264 | VideoCodec::H265),
            Container::Mov => matches!(
                self.codec,
                VideoCodec::H264 | VideoCodec::H265 | VideoCodec::Prores
            ),
            Container::Webm => matches!(self.codec, VideoCodec::Vp9),
            _ => true,
        };
        if !ok {
            return Err(RenderError::Bad(format!(
                "{:?} cannot hold {:?}",
                self.container, self.codec
            )));
        }
        if !self.audio_only() && !(120..=4320).contains(&self.resolution) {
            return Err(RenderError::Bad(
                "resolution must be between 120 and 4320".into(),
            ));
        }
        if let Some(b) = self.bitrate_kbps {
            if !(100..=200_000).contains(&b) {
                return Err(RenderError::Bad("bitrate must be 100–200000 kbps".into()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineRequest {
    pub timeline: Timeline,
    #[serde(default)]
    pub export: ExportSettings,
    pub entitlements: Entitlements,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineReport {
    pub output_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration: f64,
    pub clamped: Vec<String>,
    pub warnings: Vec<String>,
    pub render_secs: f64,
}

/// Colour presets for clips (`filter`), all built from stock ffmpeg filters.
pub const FILTERS: &[(&str, &str)] = &[
    ("none", "null"),
    ("warm", "colortemperature=temperature=4600:mix=0.7"),
    ("cool", "colortemperature=temperature=9000:mix=0.7"),
    ("vivid", "eq=saturation=1.35:contrast=1.06"),
    ("punch", "eq=contrast=1.18:saturation=1.22:gamma=0.96"),
    ("mono", "hue=s=0"),
    ("noir", "hue=s=0,eq=contrast=1.35:brightness=-0.03"),
    ("matte", "curves=all='0/0.07 1/0.93',eq=saturation=0.85"),
    ("retro", "curves=preset=vintage"),
    ("film", "curves=preset=increase_contrast,eq=saturation=0.9"),
    ("sunset", "colorchannelmixer=rr=1.08:gg=0.97:bb=0.86"),
    (
        "teal-orange",
        "colorbalance=rs=-0.08:bs=0.08:rh=0.08:bh=-0.08",
    ),
    ("dream", "gblur=sigma=1.2,eq=brightness=0.04:saturation=1.1"),
    ("vignette", "vignette=PI/5"),
];

pub fn filter_chain(name: &str) -> Option<&'static str> {
    FILTERS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

const HDR_TONEMAP: &str = "zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=tonemap=hable:desat=0,zscale=t=bt709:m=bt709:r=tv,format=yuv420p";

/// atempo accepts 0.5–2.0 per instance; chain for other speeds.
fn atempo(speed: f64) -> String {
    let mut s = speed.clamp(0.25, 4.0);
    let mut parts = vec![];
    while s > 2.0 {
        parts.push("atempo=2.0".to_string());
        s /= 2.0;
    }
    while s < 0.5 {
        parts.push("atempo=0.5".to_string());
        s /= 0.5;
    }
    parts.push(format!("atempo={s:.5}"));
    parts.join(",")
}

/// Piecewise-linear ffmpeg expression in `t` for one keyframed property.
pub fn kf_expr(points: &[(f64, f64)], t0: f64) -> String {
    if points.is_empty() {
        return "0".into();
    }
    let mut p: Vec<(f64, f64)> = points.iter().map(|(t, v)| (t + t0, *v)).collect();
    p.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut e = format!("{:.5}", p[p.len() - 1].1);
    for i in (0..p.len()).rev() {
        if i == 0 {
            e = format!("if(lt(t,{:.4}),{:.5},{e})", p[0].0, p[0].1);
        } else {
            let (ta, va) = p[i - 1];
            let (tb, vb) = p[i];
            let span = (tb - ta).max(1e-3);
            e = format!(
                "if(lt(t,{tb:.4}),{va:.5}+({:.5})*(t-{ta:.4})/{span:.4},{e})",
                vb - va
            );
        }
    }
    e
}

fn ff_color(c: Rgba) -> String {
    format!(
        "0x{:02X}{:02X}{:02X}@{:.3}",
        c.r,
        c.g,
        c.b,
        c.a as f64 / 255.0
    )
}

fn esc_path(p: &Path) -> String {
    p.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace(':', "\\:")
        .replace('\'', "\\'")
}

struct Input {
    path: PathBuf,
    info: MediaInfo,
}

pub fn render_timeline(
    db: &FontDb,
    req: &TimelineRequest,
    output: &Path,
) -> Result<TimelineReport, RenderError> {
    let lane = req.timeline.tracks.iter().position(|t| {
        t.kind == TrackKind::Caption
            && !t.hidden
            && t.caption
                .as_ref()
                .is_some_and(|c| c.behind_subject && !c.words.is_empty())
    });
    let Some(lane) = lane else {
        return render_timeline_inner(db, req, output);
    };
    if req.export.audio_only()
        || req.export.container != Container::Mp4
        || req.export.codec != VideoCodec::H264
    {
        let mut rep = render_timeline_inner(db, req, output)?;
        rep.warnings.push(
            "captions behind the speaker work only for MP4 (H.264) exports; drawn in front instead"
                .into(),
        );
        return Ok(rep);
    }
    behind_subject_pass(db, req, output, lane)
}

/// Two passes: the timeline without captions, then the captions burned onto it with the person in front.
fn behind_subject_pass(
    db: &FontDb,
    req: &TimelineRequest,
    output: &Path,
    lane: usize,
) -> Result<TimelineReport, RenderError> {
    let t0 = std::time::Instant::now();
    let cap = req.timeline.tracks[lane]
        .caption
        .clone()
        .unwrap_or_default();
    let mut base_req = req.clone();
    base_req.timeline.tracks[lane].hidden = true;
    // the second pass adds the watermark, so the first one never draws it twice
    base_req.entitlements.watermark = false;
    let base_path = output.with_extension("base.mp4");
    let base = render_timeline_inner(db, &base_req, &base_path)?;
    let res = base.width.min(base.height);
    let r = video::render(
        db,
        &RenderRequest {
            input: Some(base_path.clone()),
            output_path: output.to_path_buf(),
            words: cap.words.clone(),
            preset: cap.preset.clone().or(Some("plain-speak".into())),
            overrides: cap.overrides.clone(),
            segment: cap.segment.clone(),
            aspect: req.timeline.aspect,
            resolution: res,
            fps: base.fps,
            output: Output::Mp4,
            delay_ms: cap.delay_ms,
            entitlements: Entitlements {
                max_height: res.max(req.entitlements.max_height),
                max_fps: base.fps.max(req.entitlements.max_fps),
                watermark: req.entitlements.watermark,
            },
            behind_subject: true,
            ..RenderRequest::default()
        },
    );
    let _ = std::fs::remove_file(&base_path);
    let r = r?;
    let mut warnings = base.warnings;
    if r.frames_matted == 0 {
        warnings.push("captions behind the speaker: no frame needed the person matte".into());
    }
    let mut clamped = base.clamped;
    clamped.extend(r.clamped.iter().cloned());
    Ok(TimelineReport {
        output_path: output.to_path_buf(),
        width: base.width,
        height: base.height,
        fps: base.fps,
        duration: base.duration,
        clamped,
        warnings,
        render_secs: t0.elapsed().as_secs_f64(),
    })
}

fn render_timeline_inner(
    db: &FontDb,
    req: &TimelineRequest,
    output: &Path,
) -> Result<TimelineReport, RenderError> {
    let t0 = std::time::Instant::now();
    let tl = &req.timeline;
    let ex = &req.export;
    ex.validate()?;
    let ent = req.entitlements;
    let mut clamped = vec![];
    let mut warnings = vec![];
    let mut res = ex.resolution;
    if res > ent.max_height {
        clamped.push(format!(
            "resolution {res} → {} (plan limit)",
            ent.max_height
        ));
        res = ent.max_height;
    }
    let mut fps = ex.fps.clamp(1, 120);
    if fps > ent.max_fps {
        clamped.push(format!("fps {fps} → {} (plan limit)", ent.max_fps));
        fps = ent.max_fps;
    }

    // ---- inputs
    let mut inputs: Vec<Input> = vec![];
    fn input_of(p: &Path, inputs: &mut Vec<Input>) -> Result<usize, RenderError> {
        if let Some(i) = inputs.iter().position(|x| x.path == p) {
            return Ok(i);
        }
        let info = inspect(p)?;
        inputs.push(Input {
            path: p.to_path_buf(),
            info,
        });
        Ok(inputs.len() - 1)
    }
    let video_track = tl
        .tracks
        .iter()
        .find(|t| t.kind == TrackKind::Video && !t.hidden);
    let mut vclips: Vec<(Clip, Option<usize>, f64)> = vec![]; // clip, input, duration on timeline
    if let Some(t) = video_track {
        let mut cl = t.clips.clone();
        cl.sort_by(|a, b| a.start.total_cmp(&b.start));
        for c in cl {
            let idx = match &c.src {
                Some(p) => Some(input_of(p, &mut inputs)?),
                None => None,
            };
            let src_len = idx
                .map(|i| inputs[i].info.duration)
                .unwrap_or(c.out.unwrap_or(c.src_in + 3.0));
            let out = c.out.unwrap_or(src_len).min(src_len.max(c.src_in + 0.04));
            if out <= c.src_in {
                return Err(RenderError::Bad(format!("clip {} has out <= in", c.id)));
            }
            let speed = c.speed.clamp(0.25, 4.0);
            vclips.push((c.clone(), idx, (out - c.src_in) / speed));
            if let Some(last) = vclips.last_mut() {
                last.0.out = Some(out);
                last.0.speed = speed;
            }
        }
    }
    let first_dims = vclips.iter().find_map(|(_, i, _)| {
        i.and_then(|i| {
            inputs[i]
                .info
                .has_video
                .then_some((inputs[i].info.width, inputs[i].info.height))
        })
    });
    let (w, h) = frame_size(tl.aspect, first_dims, res);
    for i in &inputs {
        warnings.extend(i.info.warnings.iter().cloned());
    }

    // ---- total length
    let mut vlen = 0.0;
    for (k, (c, _, d)) in vclips.iter().enumerate() {
        let tr = if k > 0 {
            c.transition
                .as_ref()
                .map(|t| t.duration.clamp(0.0, d.min(vclips[k - 1].2) * 0.9))
                .unwrap_or(0.0)
        } else {
            0.0
        };
        vlen += d - tr;
    }
    let mut others_end: f64 = 0.0;
    let mut aclips: Vec<(Clip, usize, bool)> = vec![]; // clip, input, is_music
    for t in tl
        .tracks
        .iter()
        .filter(|t| matches!(t.kind, TrackKind::Audio | TrackKind::Music) && !t.muted)
    {
        for c in &t.clips {
            let Some(p) = &c.src else { continue };
            let i = input_of(p, &mut inputs)?;
            if !inputs[i].info.has_audio {
                return Err(RenderError::Bad(format!("{} has no audio", p.display())));
            }
            let out = c
                .out
                .unwrap_or(inputs[i].info.duration)
                .min(inputs[i].info.duration);
            let mut c2 = c.clone();
            c2.out = Some(out);
            c2.speed = c.speed.clamp(0.25, 4.0);
            others_end = others_end.max(c.start + (out - c.src_in).max(0.0) / c2.speed);
            aclips.push((c2, i, t.kind == TrackKind::Music));
        }
    }
    let texts: Vec<&Clip> = tl
        .tracks
        .iter()
        .filter(|t| t.kind == TrackKind::Text && !t.hidden)
        .flat_map(|t| t.clips.iter())
        .filter(|c| c.text.is_some())
        .collect();
    for c in &texts {
        others_end = others_end.max(c.end.unwrap_or(c.start + 3.0));
    }
    let caption = tl
        .tracks
        .iter()
        .find(|t| t.kind == TrackKind::Caption && !t.hidden)
        .and_then(|t| t.caption.clone())
        .filter(|c| !c.words.is_empty());
    if let Some(c) = &caption {
        others_end = others_end.max(
            c.words.iter().map(|w| w.end).fold(0.0, f64::max) + c.delay_ms.max(0) as f64 / 1000.0,
        );
    }
    let total = tl.duration.unwrap_or(vlen.max(others_end));
    if total <= 0.0 {
        return Err(RenderError::Bad("timeline is empty".into()));
    }

    let work = output.with_extension("parts");
    std::fs::create_dir_all(&work)?;
    let mut g = String::new();
    let audio_only = ex.audio_only();
    let bg = format!(
        "0x{:02X}{:02X}{:02X}",
        tl.background.r, tl.background.g, tl.background.b
    );

    // ---- caption layer (alpha), rendered by our rasterizer
    let mut extra_inputs: Vec<PathBuf> = vec![];
    if let (Some(c), false) = (&caption, audio_only) {
        let cap_path = work.join("captions.mov");
        video::render(
            db,
            &RenderRequest {
                input: None,
                output_path: cap_path.clone(),
                words: c.words.clone(),
                preset: c.preset.clone().or(Some("plain-speak".into())),
                overrides: c.overrides.clone(),
                segment: c.segment.clone(),
                aspect: tl.aspect,
                resolution: res,
                fps,
                output: Output::AlphaMov,
                delay_ms: c.delay_ms,
                entitlements: Entitlements {
                    max_height: res.max(ent.max_height),
                    max_fps: fps.max(ent.max_fps),
                    watermark: false,
                },
                duration: Some(total),
                ..RenderRequest::default()
            },
        )?;
        extra_inputs.push(cap_path);
    }

    // ---- video chain
    if !audio_only {
        let mut labels = vec![];
        for (k, (c, idx, d)) in vclips.iter().enumerate() {
            let fit = c.fit.unwrap_or(Fit::Contain);
            let scale = match fit {
                Fit::Contain => format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color={bg}"),
                Fit::Cover => format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}"),
            };
            let mut chain = match idx.filter(|i| inputs[*i].info.has_video) {
                Some(i) => {
                    let hdr = if inputs[i].info.hdr {
                        format!("{HDR_TONEMAP},")
                    } else {
                        String::new()
                    };
                    format!(
                        "[{i}:v]trim=start={:.4}:end={:.4},setpts=(PTS-STARTPTS)/{:.5},{hdr}{scale},fps={fps},format=yuv420p,setsar=1",
                        c.src_in,
                        c.out.unwrap_or(0.0),
                        c.speed
                    )
                }
                None => format!("color=c={bg}:s={w}x{h}:r={fps}:d={d:.4},format=yuv420p,setsar=1"),
            };
            if let Some(f) = &c.filter {
                let f = filter_chain(f)
                    .ok_or_else(|| RenderError::Bad(format!("unknown filter {f}")))?;
                if f != "null" {
                    let _ = write!(chain, ",{f}");
                }
            }
            if let Some(a) = &c.adjust {
                let _ = write!(
                    chain,
                    ",eq=brightness={:.3}:contrast={:.3}:saturation={:.3}",
                    a.brightness.clamp(-1.0, 1.0),
                    a.contrast.clamp(0.0, 3.0),
                    a.saturation.clamp(0.0, 3.0)
                );
            }
            if c.fade_in > 0.0 {
                let _ = write!(chain, ",fade=t=in:st=0:d={:.3}", c.fade_in.min(*d));
            }
            if c.fade_out > 0.0 {
                let _ = write!(
                    chain,
                    ",fade=t=out:st={:.3}:d={:.3}",
                    (d - c.fade_out).max(0.0),
                    c.fade_out.min(*d)
                );
            }
            let _ = writeln!(g, "{chain}[v{k}];");
            labels.push(format!("v{k}"));
        }
        // join with xfade / concat
        let mut cur = if labels.is_empty() {
            let _ = writeln!(
                g,
                "color=c={bg}:s={w}x{h}:r={fps}:d={total:.4},format=yuv420p,setsar=1[vbase];"
            );
            "vbase".to_string()
        } else {
            labels[0].clone()
        };
        let mut acc = vclips.first().map(|x| x.2).unwrap_or(total);
        for k in 1..labels.len() {
            let (c, _, d) = &vclips[k];
            let tr = c.transition.as_ref().map(|t| {
                (
                    t.kind.clone(),
                    t.duration.clamp(0.0, d.min(vclips[k - 1].2) * 0.9),
                )
            });
            let out = format!("vj{k}");
            match tr {
                Some((kind, td)) if td > 0.01 => {
                    let kind = if kind.chars().all(|ch| ch.is_ascii_alphanumeric()) {
                        kind
                    } else {
                        "fade".into()
                    };
                    let _ = writeln!(
                        g,
                        "[{cur}][{}]xfade=transition={kind}:duration={td:.4}:offset={:.4}[{out}];",
                        labels[k],
                        acc - td
                    );
                    acc += d - td;
                }
                _ => {
                    let _ = writeln!(g, "[{cur}][{}]concat=n=2:v=1:a=0[{out}];", labels[k]);
                    acc += d;
                }
            }
            cur = out;
        }
        if acc < total - 0.01 {
            let _ = writeln!(g, "color=c={bg}:s={w}x{h}:r={fps}:d={:.4},format=yuv420p,setsar=1[vpad];[{cur}][vpad]concat=n=2:v=1:a=0[vpd];", total - acc);
            cur = "vpd".into();
        }
        // text overlays
        for (k, c) in texts.iter().enumerate() {
            let ts = c.text.as_ref().expect("filtered");
            let tf = work.join(format!("text{k}.txt"));
            std::fs::write(&tf, &ts.text)?;
            let family = ts
                .font
                .clone()
                .filter(|f| db.family(f).is_some())
                .unwrap_or_else(|| Script::detect(&ts.text).noto().to_string());
            let fam = db
                .family(&family)
                .or_else(|| db.family("Noto Sans"))
                .ok_or_else(|| RenderError::Bad("font pack missing".into()))?;
            let file = db.root.join(&fam.files[0].file);
            let start = c.start;
            let end = c.end.unwrap_or(start + 3.0);
            let prop = |f: fn(&Keyframe) -> Option<f64>, base: f64| -> String {
                let pts: Vec<(f64, f64)> = c
                    .keyframes
                    .iter()
                    .filter_map(|k| f(k).map(|v| (k.t, v)))
                    .collect();
                if pts.is_empty() {
                    format!("{base:.5}")
                } else {
                    kf_expr(&pts, start)
                }
            };
            let alpha = prop(|k| k.opacity, 1.0);
            let x = prop(|k| k.x, ts.x);
            let y = prop(|k| k.y, ts.y);
            let scale = prop(|k| k.scale, 1.0);
            let size = format!("{:.2}*({scale})", ts.size.clamp(0.01, 0.5) * h as f64);
            let mut dt = format!(
                "drawtext=fontfile='{}':textfile='{}':fontsize='{size}':fontcolor={}:alpha='{alpha}':x='({x})*w-tw/2':y='({y})*h-th/2':enable='between(t,{start:.4},{end:.4})'",
                esc_path(&file),
                esc_path(&tf),
                ff_color(ts.color)
            );
            if ts.outline > 0.0 {
                let _ = write!(
                    dt,
                    ":borderw={:.1}:bordercolor=black@0.85",
                    ts.outline * h as f64 / 1000.0
                );
            }
            if let Some(b) = ts.box_color {
                let _ = write!(
                    dt,
                    ":box=1:boxcolor={}:boxborderw={}",
                    ff_color(b),
                    (h / 90).max(4)
                );
            }
            let out = format!("vt{k}");
            let _ = writeln!(g, "[{cur}]{dt}[{out}];");
            cur = out;
        }
        if !extra_inputs.is_empty() {
            let ci = inputs.len();
            let _ = writeln!(g, "[{ci}:v]scale={w}:{h}[capl];[{cur}][capl]overlay=0:0:format=auto:shortest=0[vcap];");
            cur = "vcap".into();
        }
        if ent.watermark {
            let fam = db
                .family("Inter")
                .or_else(|| db.family("Noto Sans"))
                .ok_or_else(|| RenderError::Bad("font pack missing".into()))?;
            let _ = writeln!(
                g,
                "[{cur}]drawtext=fontfile='{}':text='Vaakya':fontsize={}:fontcolor=white@0.55:x=w-tw-{m}:y=h-th-{m}[vwm];",
                esc_path(&db.root.join(&fam.files[0].file)),
                (h / 40).max(12),
                m = (h / 40).max(8)
            );
            cur = "vwm".into();
        }
        let _ = writeln!(
            g,
            "[{cur}]trim=end={total:.4},setpts=PTS-STARTPTS,format=yuv420p[vout];"
        );
    }

    // ---- audio
    let fmt = "aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo";
    let mut voice: Vec<String> = vec![];
    let mut music: Vec<String> = vec![];
    if !video_track.is_some_and(|t| t.muted) {
        let mut acc = 0.0;
        for (k, (c, idx, d)) in vclips.iter().enumerate() {
            let tr = if k > 0 {
                c.transition
                    .as_ref()
                    .map(|t| t.duration.clamp(0.0, d.min(vclips[k - 1].2) * 0.9))
                    .unwrap_or(0.0)
            } else {
                0.0
            };
            let start = acc - tr;
            acc = start + d;
            let Some(i) = idx.filter(|i| inputs[*i].info.has_audio) else {
                continue;
            };
            let mut ch = format!(
                "[{i}:a]atrim=start={:.4}:end={:.4},asetpts=PTS-STARTPTS,{},volume={:.3}",
                c.src_in,
                c.out.unwrap_or(0.0),
                atempo(c.speed),
                c.volume.clamp(0.0, 4.0)
            );
            if c.fade_in > 0.0 {
                let _ = write!(ch, ",afade=t=in:st=0:d={:.3}", c.fade_in);
            }
            if c.fade_out > 0.0 {
                let _ = write!(
                    ch,
                    ",afade=t=out:st={:.3}:d={:.3}",
                    (d - c.fade_out).max(0.0),
                    c.fade_out
                );
            }
            let ms = (start.max(0.0) * 1000.0).round() as i64;
            let _ = writeln!(g, "{ch},{fmt},adelay={ms}:all=1[av{k}];");
            voice.push(format!("av{k}"));
        }
    }
    for (k, (c, i, is_music)) in aclips.iter().enumerate() {
        let d = (c.out.unwrap_or(0.0) - c.src_in) / c.speed;
        let mut ch = format!(
            "[{i}:a]atrim=start={:.4}:end={:.4},asetpts=PTS-STARTPTS,{},volume={:.3}",
            c.src_in,
            c.out.unwrap_or(0.0),
            atempo(c.speed),
            c.volume.clamp(0.0, 4.0)
        );
        if c.fade_in > 0.0 {
            let _ = write!(ch, ",afade=t=in:st=0:d={:.3}", c.fade_in);
        }
        if c.fade_out > 0.0 {
            let _ = write!(
                ch,
                ",afade=t=out:st={:.3}:d={:.3}",
                (d - c.fade_out).max(0.0),
                c.fade_out
            );
        }
        let ms = (c.start.max(0.0) * 1000.0).round() as i64;
        let _ = writeln!(g, "{ch},{fmt},adelay={ms}:all=1[ax{k}];");
        if *is_music {
            music.push(format!("ax{k}"))
        } else {
            voice.push(format!("ax{k}"))
        }
    }
    let mix = |g: &mut String, ls: &[String], out: &str| {
        if ls.len() == 1 {
            let _ = writeln!(g, "[{}]anull[{out}];", ls[0]);
        } else {
            let ins: String = ls.iter().map(|l| format!("[{l}]")).collect();
            let _ = writeln!(
                g,
                "{ins}amix=inputs={}:duration=longest:normalize=0[{out}];",
                ls.len()
            );
        }
    };
    let has_audio = !voice.is_empty() || !music.is_empty();
    if has_audio {
        if !voice.is_empty() {
            mix(&mut g, &voice, "voice");
        }
        if !music.is_empty() {
            mix(&mut g, &music, "music");
        }
        let fin = match (voice.is_empty(), music.is_empty()) {
            (false, false) if tl.ducking.enabled => {
                let _ = writeln!(
                    g,
                    "[voice]asplit=2[voice1][vsc];[music][vsc]sidechaincompress=threshold=0.02:ratio={:.1}:attack=20:release=350[ducked];[voice1][ducked]amix=inputs=2:duration=longest:normalize=0[amixed];",
                    tl.ducking.ratio.clamp(1.0, 20.0)
                );
                "amixed"
            }
            (false, false) => {
                let _ = writeln!(
                    g,
                    "[voice][music]amix=inputs=2:duration=longest:normalize=0[amixed];"
                );
                "amixed"
            }
            (false, true) => "voice",
            _ => "music",
        };
        let _ = writeln!(
            g,
            "[{fin}]apad=whole_dur={total:.4},atrim=end={total:.4},asetpts=PTS-STARTPTS[aout]"
        );
    } else if audio_only {
        return Err(RenderError::Bad(
            "nothing to export: the timeline has no audio".into(),
        ));
    }
    let graph = g.trim_end().trim_end_matches(';').to_string();
    std::fs::write(work.join("graph.txt"), &graph)?;

    // ---- encode
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-nostdin"]);
    for i in &inputs {
        cmd.arg("-i").arg(&i.path);
    }
    for p in &extra_inputs {
        cmd.arg("-i").arg(p);
    }
    cmd.arg("-filter_complex_script")
        .arg(work.join("graph.txt"));
    if !audio_only {
        cmd.args(["-map", "[vout]", "-r", &fps.to_string()]);
    }
    if has_audio {
        cmd.args(["-map", "[aout]"]);
    }
    let (crf264, crf265, crfvp9, preset) = match ex.quality {
        Quality::Draft => (28, 30, 40, "veryfast"),
        Quality::Standard => (23, 26, 33, "medium"),
        Quality::High => (19, 22, 28, "slow"),
        Quality::Max => (16, 19, 24, "slow"),
    };
    let br = |cmd: &mut Command, b: u32| {
        cmd.args([
            "-b:v",
            &format!("{b}k"),
            "-maxrate",
            &format!("{}k", b * 3 / 2),
            "-bufsize",
            &format!("{}k", b * 2),
        ]);
    };
    let abr = format!("{}k", ex.audio_kbps.clamp(64, 512));
    match ex.container {
        Container::M4a => {
            cmd.args(["-vn", "-c:a", "aac", "-b:a", &abr]);
        }
        Container::Mp3 => {
            cmd.args(["-vn", "-c:a", "libmp3lame", "-b:a", &abr]);
        }
        Container::Wav => {
            cmd.args(["-vn", "-c:a", "pcm_s16le"]);
        }
        _ => {
            match ex.codec {
                VideoCodec::H264 => {
                    cmd.args(["-c:v", "libx264", "-preset", preset, "-pix_fmt", "yuv420p"]);
                    match ex.bitrate_kbps {
                        Some(b) => br(&mut cmd, b),
                        None => {
                            cmd.args(["-crf", &crf264.to_string()]);
                        }
                    }
                }
                VideoCodec::H265 => {
                    cmd.args([
                        "-c:v",
                        "libx265",
                        "-preset",
                        if preset == "slow" { "medium" } else { "fast" },
                        "-pix_fmt",
                        "yuv420p",
                        "-tag:v",
                        "hvc1",
                        "-x265-params",
                        "log-level=error",
                    ]);
                    match ex.bitrate_kbps {
                        Some(b) => br(&mut cmd, b),
                        None => {
                            cmd.args(["-crf", &crf265.to_string()]);
                        }
                    }
                }
                VideoCodec::Prores => {
                    cmd.args([
                        "-c:v",
                        "prores_ks",
                        "-profile:v",
                        "3",
                        "-pix_fmt",
                        "yuv422p10le",
                    ]);
                }
                VideoCodec::Vp9 => {
                    cmd.args([
                        "-c:v",
                        "libvpx-vp9",
                        "-row-mt",
                        "1",
                        "-deadline",
                        "good",
                        "-cpu-used",
                        if preset == "veryfast" { "8" } else { "4" },
                        "-pix_fmt",
                        "yuv420p",
                    ]);
                    match ex.bitrate_kbps {
                        Some(b) => br(&mut cmd, b),
                        None => {
                            cmd.args(["-crf", &crfvp9.to_string(), "-b:v", "0"]);
                        }
                    }
                }
            }
            if has_audio {
                match (ex.container, ex.codec) {
                    (Container::Webm, _) => cmd.args(["-c:a", "libopus", "-b:a", &abr]),
                    (Container::Mov, VideoCodec::Prores) => cmd.args(["-c:a", "pcm_s16le"]),
                    _ => cmd.args(["-c:a", "aac", "-b:a", &abr]),
                };
            }
            if matches!(ex.container, Container::Mp4 | Container::Mov) {
                cmd.args(["-movflags", "+faststart"]);
            }
        }
    }
    cmd.arg("-t").arg(format!("{total:.4}")).arg(output);
    let out = cmd.output()?;
    let _ = std::fs::remove_dir_all(&work);
    if !out.status.success() {
        return Err(RenderError::Ffmpeg(ffmpeg_failure(&out)));
    }
    Ok(TimelineReport {
        output_path: output.to_path_buf(),
        width: if audio_only { 0 } else { w },
        height: if audio_only { 0 } else { h },
        fps: if audio_only { 0 } else { fps },
        duration: total,
        clamped,
        warnings,
        render_secs: t0.elapsed().as_secs_f64(),
    })
}

/// A readable ffmpeg failure: exit status (or the signal that killed it) plus the end of stderr, where
/// ffmpeg prints the actual reason. Never empty.
pub(crate) fn ffmpeg_failure(out: &std::process::Output) -> String {
    let err = String::from_utf8_lossy(&out.stderr);
    let tail: String = {
        let chars: Vec<char> = err.trim().chars().collect();
        chars[chars.len().saturating_sub(1500)..].iter().collect()
    };
    let status = match out.status.code() {
        Some(c) => format!("ffmpeg exited with code {c}"),
        None => "ffmpeg was killed by a signal (often out of memory)".to_string(),
    };
    if tail.is_empty() {
        status
    } else {
        format!("{status}: {tail}")
    }
}
