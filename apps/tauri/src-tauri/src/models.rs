//! Downloadable on-device ASR models (whisper.cpp ggml). Files are fetched by Rust (the webview
//! never gets network/fs access for this), streamed to `<app data>/models/<file>.part`, checked
//! against the pinned size + SHA-256, then renamed into place.
//!
//! Sizes and SHA-256 are the Hugging Face LFS values for `ggerganov/whisper.cpp` (read from
//! https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/main on 2026-12-27; the local
//! `models/ggml-tiny.bin` hashed to the same value).

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ModelSpec {
    pub id: &'static str,
    pub file: &'static str,
    pub label: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    /// Suggested use, shown in the UI.
    pub note: &'static str,
}

const HF_BASE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/";

pub const MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "tiny",
        file: "ggml-tiny.bin",
        label: "Tiny (75 MB)",
        bytes: 77_691_713,
        sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
        note: "fastest; drafts; phones",
    },
    ModelSpec {
        id: "base",
        file: "ggml-base.bin",
        label: "Base (142 MB)",
        bytes: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
        note: "good English on phones",
    },
    ModelSpec {
        id: "small-q5_1",
        file: "ggml-small-q5_1.bin",
        label: "Small q5_1 (181 MB)",
        bytes: 190_085_487,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
        note: "better accuracy; laptops",
    },
    ModelSpec {
        id: "large-v3-turbo-q5_0",
        file: "ggml-large-v3-turbo-q5_0.bin",
        label: "Large v3 Turbo q5_0 (547 MB)",
        bytes: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        note: "best accuracy; desktop with GPU (Metal/Vulkan/CUDA)",
    },
];

pub fn spec(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|m| m.id == id)
}

pub fn url(m: &ModelSpec) -> String {
    format!("{HF_BASE}{}", m.file)
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelStatus {
    #[serde(flatten)]
    pub spec: ModelSpec,
    pub downloaded: bool,
    pub path: Option<String>,
}

pub fn status(dir: &Path) -> Vec<ModelStatus> {
    MODELS
        .iter()
        .map(|m| {
            let p = dir.join(m.file);
            let ok = std::fs::metadata(&p)
                .map(|md| md.len() == m.bytes)
                .unwrap_or(false);
            ModelStatus {
                spec: *m,
                downloaded: ok,
                path: ok.then(|| p.display().to_string()),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub id: String,
    pub received: u64,
    pub total: u64,
    pub done: bool,
}

/// Blocking download with integrity check. `on_progress` is throttled to ~4 Hz.
pub fn download(
    m: &ModelSpec,
    dir: &Path,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    let final_path = dir.join(m.file);
    let part = dir.join(format!("{}.part", m.file));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(Duration::from_secs(60)))
        .build()
        .into();
    let mut resp = agent
        .get(&url(m))
        .call()
        .map_err(|e| format!("download {}: {e}", m.file))?;
    let mut reader = resp.body_mut().with_config().limit(m.bytes + 1).reader();
    let mut out = std::fs::File::create(&part).map_err(|e| format!("create {}: {e}", part.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let mut received = 0u64;
    let mut last = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(out);
            let _ = std::fs::remove_file(&part);
            return Err("cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| format!("read: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| format!("write: {e}"))?;
        received += n as u64;
        if last.elapsed() >= Duration::from_millis(250) {
            last = Instant::now();
            on_progress(Progress {
                id: m.id.into(),
                received,
                total: m.bytes,
                done: false,
            });
        }
    }
    out.sync_all().map_err(|e| format!("fsync: {e}"))?;
    drop(out);
    let digest: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if received != m.bytes || digest != m.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "integrity check failed for {} (got {received} bytes, sha256 {digest})",
            m.file
        ));
    }
    std::fs::rename(&part, &final_path).map_err(|e| format!("rename: {e}"))?;
    on_progress(Progress {
        id: m.id.into(),
        received,
        total: m.bytes,
        done: true,
    });
    Ok(final_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_consistent() {
        for m in MODELS {
            assert_eq!(m.sha256.len(), 64, "{}", m.id);
            assert!(m.file.starts_with("ggml-") && m.file.ends_with(".bin"));
            assert!(url(m).starts_with("https://huggingface.co/"));
        }
        assert!(spec("tiny").is_some() && spec("nope").is_none());
    }

    #[test]
    fn status_detects_size_match_only() {
        let d = std::env::temp_dir().join(format!("vaakya-app-models-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("ggml-tiny.bin"), b"short").unwrap();
        let s = status(&d);
        assert!(!s.iter().find(|m| m.spec.id == "tiny").unwrap().downloaded);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
