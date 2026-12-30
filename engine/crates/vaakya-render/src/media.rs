//! Media inspection for uploads: everything the editor and renderer must know before accepting a
//! file — codecs, display size after rotation, variable frame rate, HDR transfer, bit depth, length —
//! plus a decode test so files ffmpeg cannot actually decode are refused up front with a clear message.

use crate::video::RenderError;
use serde::Serialize;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct MediaInfo {
    pub duration: f64,
    pub container: String,
    pub has_video: bool,
    pub has_audio: bool,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    /// Coded size.
    pub coded_width: u32,
    pub coded_height: u32,
    /// Display size (after rotation).
    pub width: u32,
    pub height: u32,
    pub rotation: i64,
    pub fps: f64,
    /// Variable frame rate: average and nominal rates disagree.
    pub vfr: bool,
    /// HDR transfer (PQ / HLG) or BT.2020 primaries.
    pub hdr: bool,
    pub color_transfer: Option<String>,
    pub bit_depth: u32,
    pub sample_rate: u32,
    pub channels: u32,
    pub warnings: Vec<String>,
}

fn rate(s: &str) -> f64 {
    let mut it = s.split('/');
    let n = it.next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let d = it.next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(1.0);
    if d > 0.0 {
        n / d
    } else {
        0.0
    }
}

/// Probe + decode test. Errors are user-presentable sentences.
pub fn inspect(path: &Path) -> Result<MediaInfo, RenderError> {
    if !path.exists() {
        return Err(RenderError::Bad("file not found".into()));
    }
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
        return Err(RenderError::Bad(
            "unsupported or damaged file (ffprobe could not read it)".into(),
        ));
    }
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| RenderError::Ffmpeg(e.to_string()))?;
    let mut m = MediaInfo {
        container: v["format"]["format_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        duration: v["format"]["duration"]
            .as_str()
            .and_then(|d| d.parse().ok())
            .unwrap_or(0.0),
        ..Default::default()
    };
    for s in v["streams"].as_array().cloned().unwrap_or_default() {
        match s["codec_type"].as_str() {
            Some("video")
                if !m.has_video && s["disposition"]["attached_pic"].as_i64() != Some(1) =>
            {
                m.has_video = true;
                m.video_codec = s["codec_name"].as_str().map(str::to_string);
                m.coded_width = s["width"].as_u64().unwrap_or(0) as u32;
                m.coded_height = s["height"].as_u64().unwrap_or(0) as u32;
                let avg = rate(s["avg_frame_rate"].as_str().unwrap_or("0/1"));
                let nominal = rate(s["r_frame_rate"].as_str().unwrap_or("0/1"));
                m.fps = if avg > 0.0 { avg } else { nominal };
                m.vfr = avg > 0.0 && nominal > 0.0 && (avg - nominal).abs() / nominal > 0.01;
                m.rotation = s["side_data_list"]
                    .as_array()
                    .and_then(|l| l.iter().find_map(|d| d["rotation"].as_i64()))
                    .or_else(|| s["tags"]["rotate"].as_str().and_then(|r| r.parse().ok()))
                    .unwrap_or(0);
                let (w, h) = (m.coded_width, m.coded_height);
                (m.width, m.height) = if m.rotation.abs() % 180 == 90 {
                    (h, w)
                } else {
                    (w, h)
                };
                m.color_transfer = s["color_transfer"].as_str().map(str::to_string);
                let prim = s["color_primaries"].as_str().unwrap_or("");
                m.hdr = matches!(
                    m.color_transfer.as_deref(),
                    Some("smpte2084") | Some("arib-std-b67")
                ) || prim == "bt2020";
                let pix = s["pix_fmt"].as_str().unwrap_or("");
                m.bit_depth = s["bits_per_raw_sample"]
                    .as_str()
                    .and_then(|b| b.parse().ok())
                    .unwrap_or(if pix.contains("10") {
                        10
                    } else if pix.contains("12") {
                        12
                    } else {
                        8
                    });
                if m.duration <= 0.0 {
                    m.duration = s["duration"]
                        .as_str()
                        .and_then(|d| d.parse().ok())
                        .unwrap_or(0.0);
                }
            }
            Some("audio") if !m.has_audio => {
                m.has_audio = true;
                m.audio_codec = s["codec_name"].as_str().map(str::to_string);
                m.sample_rate = s["sample_rate"]
                    .as_str()
                    .and_then(|r| r.parse().ok())
                    .unwrap_or(0);
                m.channels = s["channels"].as_u64().unwrap_or(0) as u32;
            }
            _ => {}
        }
    }
    if !m.has_video && !m.has_audio {
        return Err(RenderError::Bad(
            "unsupported file: no audio or video stream".into(),
        ));
    }
    // decode test (first second of each used stream): catches codecs ffprobe names but ffmpeg cannot decode
    let dec = Command::new("ffmpeg")
        .args(["-v", "error", "-xerror", "-t", "1"])
        .arg("-i")
        .arg(path)
        .args(["-map", "0:v:0?", "-map", "0:a:0?", "-f", "null", "-"])
        .output()?;
    if !dec.status.success() {
        let e = String::from_utf8_lossy(&dec.stderr);
        let line = e
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("decode failed");
        return Err(RenderError::Bad(format!(
            "unsupported codec: this file can't be decoded ({})",
            line.chars().take(160).collect::<String>()
        )));
    }
    if m.duration <= 0.0 {
        return Err(RenderError::Bad("invalid file: zero length".into()));
    }
    if m.vfr {
        m.warnings
            .push("variable frame rate: converted to a constant frame rate on export".into());
    }
    if m.rotation != 0 {
        m.warnings.push(format!(
            "rotated {}°: shown upright automatically",
            m.rotation
        ));
    }
    if m.hdr {
        m.warnings
            .push("HDR video: tone-mapped to SDR (BT.709) on export".into());
    }
    if !m.has_audio {
        m.warnings
            .push("no audio track: captions need speech; you can still add music and text".into());
    }
    if m.duration > 3.0 * 3600.0 {
        m.warnings
            .push("very long video: processing can take a while".into());
    }
    Ok(m)
}
