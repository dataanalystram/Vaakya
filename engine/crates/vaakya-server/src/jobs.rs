//! Job records and their crash-safe persistence (one JSON file per job,
//! written via temp file + rename so a crash never leaves a torn record).

use crate::pipeline::{JobResult, OutputScript};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use vaakya_core::metering::Quota;
use vaakya_core::segment::SegmentParams;
use vaakya_core::translit::RomanOptions;
use vaakya_core::trim::TrimParams;
use vaakya_providers::{ProviderSpec, RoutingProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRequest {
    /// Account id in the Payload app (used for metering records).
    pub account: String,
    /// Path of the media file, relative to the server's media root. Empty when `media_url` is used.
    #[serde(default)]
    pub media_path: String,
    /// Remote media instead of `media_path`: https presigned R2 GET URL or an app URL. The engine
    /// streams it to a temp file (deleted after the job). Requires an HMAC-signed request.
    #[serde(default)]
    pub media_url: Option<String>,
    /// Byte cap for `media_url` from the user's plan; clamped by `VAAKYA_FETCH_MAX_MB`.
    #[serde(default)]
    pub media_max_bytes: Option<u64>,
    /// Presigned PUT URL for the captions file. Requires an HMAC-signed request.
    #[serde(default)]
    pub upload_url: Option<String>,
    /// Object key to report back for the upload (defaults to the URL path).
    #[serde(default)]
    pub upload_key: Option<String>,
    /// Content-Type to PUT with (must match the presign, if it was signed). Default by format.
    #[serde(default)]
    pub upload_content_type: Option<String>,
    /// What to upload: srt (default) | srt_roman | vtt | ass | txt | json (the whole result).
    #[serde(default)]
    pub upload_format: Option<String>,
    /// ISO 639-1 language, or None for auto-detect.
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub script: OutputScript,
    #[serde(default)]
    pub roman: RomanOptions,
    #[serde(default)]
    pub segment: SegmentParams,
    /// Run Auto Trim analysis too.
    #[serde(default)]
    pub trim: Option<TrimParams>,
    /// Remaining balances; None fields = unmetered.
    #[serde(default)]
    pub quota: Quota,
    /// Caller's idempotency key: same key returns the same job.
    #[serde(default)]
    pub idempotency_key: Option<String>,
    /// The user's own transcription key, as sent by the Payload app
    /// (`provider: {kind, base_url, api_key, model}`). Without a routing
    /// profile the job runs on this provider only (no fallback to our pool).
    /// The key is never written to disk (see `ProviderSpec`).
    #[serde(default)]
    pub provider: Option<ProviderSpec>,
    /// Every saved key the routing profile may use (matched by name/kind).
    #[serde(default)]
    pub providers: Vec<ProviderSpec>,
    /// Per-user (language × task) → provider chain. None = built-in defaults.
    #[serde(default)]
    pub routing: Option<RoutingProfile>,
    /// "Key stays on my device": the user's browser or desktop app called the provider itself
    /// with a key this server never receives, and sends the provider's raw reply here. The job
    /// skips speech recognition and builds captions, Roman text and Auto Trim from it.
    #[serde(default)]
    pub device_transcript: Option<DeviceTranscript>,
}

/// A transcript fetched on the user's device (see [`JobRequest::device_transcript`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceTranscript {
    /// Provider whose reply format `raw` is in: "elevenlabs" (Scribe).
    pub provider: String,
    /// The provider's JSON reply, unchanged.
    pub raw: serde_json::Value,
}

impl JobRequest {
    /// The upload target, if `upload_url` is set.
    pub fn upload_target(&self) -> Option<crate::remote::UploadTarget> {
        self.upload_url
            .as_ref()
            .map(|u| crate::remote::UploadTarget {
                url: u.clone(),
                key: self.upload_key.clone(),
                content_type: self.upload_content_type.clone(),
            })
    }

    /// Carries a remote URL (fetch or upload) — these need a signed request.
    pub fn uses_remote(&self) -> bool {
        self.media_url.is_some() || self.upload_url.is_some()
    }

    /// `provider` and `providers` together, `provider` first.
    pub fn all_providers(&self) -> Vec<ProviderSpec> {
        self.provider
            .iter()
            .chain(self.providers.iter())
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub status: JobStatus,
    pub request: JobRequest,
    pub result: Option<JobResult>,
    pub error: Option<String>,
    pub error_code: Option<String>,
    pub attempts: u32,
    /// Where the captions were PUT (`upload_url` jobs).
    #[serde(default)]
    pub upload: Option<crate::remote::UploadResult>,
    /// Bytes downloaded from `media_url`.
    #[serde(default)]
    pub media_bytes: Option<u64>,
    pub created_unix: u64,
    pub updated_unix: u64,
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct JobStore {
    dir: PathBuf,
}

impl JobStore {
    pub fn open(dir: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    pub fn save(&self, job: &Job) -> std::io::Result<()> {
        let tmp = self.dir.join(format!(".{}.tmp", job.id));
        let data = serde_json::to_vec_pretty(job).map_err(std::io::Error::other)?;
        std::fs::write(&tmp, data)?;
        std::fs::File::open(&tmp)?.sync_all()?;
        std::fs::rename(&tmp, self.path(&job.id))
    }

    pub fn load_all(&self) -> std::io::Result<Vec<Job>> {
        let mut v = vec![];
        for e in std::fs::read_dir(&self.dir)? {
            let p = e?.path();
            if p.extension().is_some_and(|x| x == "json") {
                if let Ok(j) = std::fs::read(&p).map(|b| serde_json::from_slice::<Job>(&b)) {
                    match j {
                        Ok(job) => v.push(job),
                        Err(_) => continue,
                    }
                }
            }
        }
        v.sort_by_key(|j| j.created_unix);
        Ok(v)
    }
}
