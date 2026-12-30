//! Remote media in / rendered files out, for deployments where the app cannot hand the engine a
//! local path (Payload on Cloudflare Workers + R2).
//!
//! * **In:** a job may carry `media_url` (a presigned R2 GET URL or an app URL). The engine streams it
//!   into `<media_root>/.fetch/<job>.<ext>` with a byte cap (the plan's limit, clamped by the
//!   operator's `VAAKYA_FETCH_MAX_MB`), a whole-transfer timeout and a content-type check. The temp
//!   file is removed when the job finishes (pass or fail) and on engine start (crash leftovers).
//!   Nothing is resumed: a retried job downloads again from byte 0.
//! * **Out:** a job may carry `upload_url` (a presigned PUT). The engine PUTs the rendered file /
//!   captions there with a fixed `Content-Length` and reports the object key.
//! * **SSRF:** only `https://` (plus `http://` in dev mode), no userinfo, and every address a host
//!   resolves to — on every redirect hop, at connect time via a guarding resolver, so DNS rebinding
//!   cannot slip past a pre-check — must be public. Loopback, private, link-local (cloud metadata
//!   169.254.169.254), CGNAT, ULA, multicast and reserved ranges are refused unless
//!   `VAAKYA_ALLOW_PRIVATE_FETCH=1` (local development and tests only). No proxy is used for these
//!   transfers (a proxy would make the address check meaningless).
//! * Presigned URLs are bearer credentials: error messages only ever show `scheme://host/path`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

/// Operator limits for remote transfers (from env in `main.rs`).
#[derive(Debug, Clone)]
pub struct FetchConfig {
    /// Allow private/loopback/link-local targets (`VAAKYA_ALLOW_PRIVATE_FETCH=1`, dev/tests only).
    /// Also permits plain `http://`.
    pub allow_private: bool,
    /// Hard ceiling for one job's downloads, whatever the request asks (`VAAKYA_FETCH_MAX_MB`).
    pub max_bytes: u64,
    /// Whole-transfer timeout per download/upload (`VAAKYA_FETCH_TIMEOUT_SECS`).
    pub timeout: Duration,
}

impl Default for FetchConfig {
    fn default() -> Self {
        Self {
            allow_private: false,
            // Largest plan in deploy/plan_limits.json is 50 GB.
            max_bytes: 50 * 1024 * 1024 * 1024,
            timeout: Duration::from_secs(1800),
        }
    }
}

impl FetchConfig {
    pub fn from_env() -> Self {
        let d = Self::default();
        let get = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
        Self {
            allow_private: std::env::var("VAAKYA_ALLOW_PRIVATE_FETCH").is_ok_and(|v| v == "1"),
            max_bytes: get("VAAKYA_FETCH_MAX_MB")
                .map(|m| m * 1024 * 1024)
                .unwrap_or(d.max_bytes),
            timeout: get("VAAKYA_FETCH_TIMEOUT_SECS")
                .map(Duration::from_secs)
                .unwrap_or(d.timeout),
        }
    }

    /// The cap for one job: the request's plan limit, never above the operator ceiling.
    pub fn cap(&self, requested: Option<u64>) -> u64 {
        requested
            .filter(|&b| b > 0)
            .map_or(self.max_bytes, |b| b.min(self.max_bytes))
    }
}

/// Machine-readable failure (`code` becomes the job's `error_code`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteError {
    pub code: &'static str,
    pub message: String,
}

impl RemoteError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for RemoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Where to PUT an output, as sent by the app.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UploadTarget {
    pub url: String,
    /// Object key reported back (e.g. `renders/<project>/<id>.mp4`). Defaults to the URL path.
    pub key: Option<String>,
    /// Must equal the Content-Type the URL was presigned with, if it was.
    pub content_type: Option<String>,
}

/// What the engine reports after a successful PUT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadResult {
    pub key: String,
    pub bytes: u64,
    pub content_type: String,
    #[serde(default)]
    pub etag: Option<String>,
}

/// A downloaded file; deleted when dropped.
#[derive(Debug)]
pub struct TempMedia {
    pub path: PathBuf,
    pub bytes: u64,
    pub content_type: String,
}

impl Drop for TempMedia {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Directory for downloads under the media root.
pub fn fetch_dir(media_root: &Path) -> PathBuf {
    media_root.join(".fetch")
}

/// Remove leftovers of jobs that were running when the engine stopped.
pub fn clean_fetch_dir(media_root: &Path) {
    if let Ok(rd) = std::fs::read_dir(fetch_dir(media_root)) {
        for e in rd.flatten() {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

pub fn ip_is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_multicast()
                || o[0] == 0
                || (o[0] == 100 && (64..128).contains(&o[1])) // CGNAT 100.64/10
                || (o[0] == 192 && o[1] == 0 && o[2] == 0) // IETF protocol assignments
                || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // benchmarking
                || o[0] >= 240)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ip_is_public(IpAddr::V4(v4));
            }
            let s = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // unique local
                || (s[0] & 0xffc0) == 0xfe80 // link local
                || (s[0] == 0x64 && s[1] == 0xff9b) // NAT64 (can embed private v4)
                || (s[0] == 0x2001 && s[1] == 0x0db8)) // documentation
        }
    }
}

/// `scheme://host/path` — never the query (it carries the presigned signature).
pub fn redact(url: &str) -> String {
    let no_q = url.split(['?', '#']).next().unwrap_or("");
    match no_q.split_once("://") {
        Some((s, rest)) => {
            // drop any userinfo
            let rest = match rest.split_once('/') {
                Some((auth, path)) => {
                    format!("{}/{}", auth.rsplit_once('@').map_or(auth, |x| x.1), path)
                }
                None => rest.rsplit_once('@').map_or(rest, |x| x.1).to_string(),
            };
            format!("{s}://{rest}")
        }
        None => "<invalid url>".into(),
    }
}

/// Syntax + literal-address check (done when the job is created; DNS is checked again at connect).
pub fn check_url(url: &str, allow_private: bool) -> Result<(), RemoteError> {
    let bad = |m: &str| RemoteError::new("media_url_invalid", m.to_string());
    if url.len() > 8192 {
        return Err(bad("URL is too long"));
    }
    let uri: ureq::http::Uri = url.parse().map_err(|_| bad("not a valid URL"))?;
    match uri.scheme_str() {
        Some("https") => {}
        Some("http") if allow_private => {}
        Some("http") => return Err(bad("only https:// URLs are accepted")),
        _ => return Err(bad("only https:// URLs are accepted")),
    }
    let auth = uri.authority().ok_or_else(|| bad("URL has no host"))?;
    if auth.as_str().contains('@') {
        return Err(bad("URLs with user:password are not accepted"));
    }
    let host = auth.host().trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err(bad("URL has no host"));
    }
    if !allow_private {
        let h = host.to_ascii_lowercase();
        let local_name = h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local");
        let private_ip = h.parse::<IpAddr>().is_ok_and(|ip| !ip_is_public(ip));
        if local_name || private_ip {
            return Err(RemoteError::new(
                "media_url_blocked",
                format!("{host} is a private or local address"),
            ));
        }
    }
    Ok(())
}

/// Refuses non-public addresses at resolve time (each redirect hop and each connection).
#[derive(Debug, Default)]
struct GuardedResolver {
    allow_private: bool,
    inner: DefaultResolver,
}

impl Resolver for GuardedResolver {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addrs = self.inner.resolve(uri, config, timeout)?;
        if !self.allow_private {
            if let Some(a) = addrs.iter().find(|a| !ip_is_public(a.ip())) {
                return Err(ureq::Error::Io(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    format!(
                        "blocked: {} resolves to non-public address {}",
                        uri.host().unwrap_or("?"),
                        a.ip()
                    ),
                )));
            }
        }
        Ok(addrs)
    }
}

fn agent(cfg: &FetchConfig) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(cfg.timeout))
        .timeout_connect(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .proxy(None)
        .https_only(!cfg.allow_private)
        .max_redirects(3)
        .build();
    ureq::Agent::with_parts(
        config,
        DefaultConnector::default(),
        GuardedResolver {
            allow_private: cfg.allow_private,
            inner: DefaultResolver::default(),
        },
    )
}

fn map_ureq(e: ureq::Error, what: &str, url: &str) -> RemoteError {
    let s = e.to_string();
    if s.contains("blocked:") {
        return RemoteError::new("media_url_blocked", format!("{what} {}: {s}", redact(url)));
    }
    if matches!(e, ureq::Error::Timeout(_)) || s.to_ascii_lowercase().contains("timeout") {
        return RemoteError::new(
            "media_fetch_timeout",
            format!("{what} {} timed out", redact(url)),
        );
    }
    let code = if what == "upload" {
        "upload_failed"
    } else {
        "media_fetch_failed"
    };
    RemoteError::new(code, format!("{what} {} failed: {s}", redact(url)))
}

const MEDIA_EXT: &[&str] = &[
    "mp4", "mov", "m4v", "webm", "mkv", "avi", "mp3", "m4a", "aac", "wav", "ogg", "opus", "flac",
];

fn ext_for_type(ct: &str) -> Option<&'static str> {
    Some(match ct {
        "video/mp4" | "application/mp4" => "mp4",
        "video/quicktime" => "mov",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "video/x-msvideo" => "avi",
        "audio/mpeg" => "mp3",
        "audio/mp4" | "audio/x-m4a" | "audio/aac" => "m4a",
        "audio/wav" | "audio/x-wav" | "audio/wave" | "audio/vnd.wave" => "wav",
        "audio/ogg" | "audio/opus" => "ogg",
        "audio/flac" | "audio/x-flac" => "flac",
        _ => return None,
    })
}

/// Accepted: `video/*`, `audio/*`, `application/mp4`, and the generic binary types R2/S3 serve when
/// no type was stored (`application/octet-stream`, `binary/octet-stream`, none). ffprobe validates
/// the bytes afterwards. Web pages, JSON and XML error bodies are refused.
pub fn content_type_ok(ct: &str) -> bool {
    ct.is_empty()
        || ct.starts_with("video/")
        || ct.starts_with("audio/")
        || ct == "application/mp4"
        || ct == "application/octet-stream"
        || ct == "binary/octet-stream"
}

/// Stream `url` into `dir/<stem>.<ext>`, at most `max_bytes`.
pub fn fetch(
    url: &str,
    dir: &Path,
    stem: &str,
    max_bytes: u64,
    cfg: &FetchConfig,
) -> Result<TempMedia, RemoteError> {
    check_url(url, cfg.allow_private)?;
    let mut r = agent(cfg)
        .get(url)
        .header("accept", "video/*, audio/*, application/octet-stream")
        .call()
        .map_err(|e| map_ureq(e, "download", url))?;
    let st = r.status().as_u16();
    if !(200..300).contains(&st) {
        let hint = if st == 403 {
            " (presigned URL expired or signed for another method?)"
        } else {
            ""
        };
        return Err(RemoteError::new(
            "media_fetch_failed",
            format!("download {} returned HTTP {st}{hint}", redact(url)),
        ));
    }
    let ct = r
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if !content_type_ok(&ct) {
        return Err(RemoteError::new(
            "media_bad_type",
            format!(
                "download {} is '{ct}', not a video or audio file",
                redact(url)
            ),
        ));
    }
    if let Some(len) = r
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
    {
        if len > max_bytes {
            return Err(too_large(max_bytes, Some(len)));
        }
    }
    let path_ext = url
        .split(['?', '#'])
        .next()
        .and_then(|p| p.rsplit('/').next())
        .and_then(|n| n.rsplit_once('.'))
        .map(|(_, e)| e.to_ascii_lowercase())
        .filter(|e| MEDIA_EXT.contains(&e.as_str()));
    let ext = path_ext
        .or_else(|| ext_for_type(&ct).map(str::to_string))
        .unwrap_or_else(|| "bin".into());
    std::fs::create_dir_all(dir)
        .map_err(|e| RemoteError::new("media_fetch_failed", format!("temp dir: {e}")))?;
    let stem: String = stem
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(80)
        .collect();
    let tmp = TempMedia {
        path: dir.join(format!("{stem}.{ext}")),
        bytes: 0,
        content_type: ct,
    };
    let mut file = std::fs::File::create(&tmp.path)
        .map_err(|e| RemoteError::new("media_fetch_failed", format!("temp file: {e}")))?;
    let mut reader = r
        .body_mut()
        .with_config()
        .limit(max_bytes.saturating_add(1))
        .reader();
    let mut buf = vec![0u8; 1 << 20];
    let mut size: u64 = 0;
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                let s = e.to_string().to_ascii_lowercase();
                if s.contains("limit") {
                    return Err(too_large(max_bytes, None));
                }
                if s.contains("timeout") || s.contains("timed out") {
                    return Err(RemoteError::new(
                        "media_fetch_timeout",
                        format!("download {} timed out", redact(url)),
                    ));
                }
                return Err(RemoteError::new(
                    "media_fetch_failed",
                    format!("download {} interrupted: {e}", redact(url)),
                ));
            }
        };
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > max_bytes {
            return Err(too_large(max_bytes, None));
        }
        file.write_all(&buf[..n])
            .map_err(|e| RemoteError::new("media_fetch_failed", format!("disk: {e}")))?;
    }
    if size == 0 {
        return Err(RemoteError::new(
            "media_fetch_failed",
            format!("download {} returned an empty body", redact(url)),
        ));
    }
    file.flush()
        .and_then(|_| file.sync_all())
        .map_err(|e| RemoteError::new("media_fetch_failed", format!("disk: {e}")))?;
    let mut tmp = tmp;
    tmp.bytes = size;
    Ok(tmp)
}

fn too_large(max: u64, len: Option<u64>) -> RemoteError {
    let mb = |b: u64| b.div_ceil(1024 * 1024);
    RemoteError::new(
        "media_too_large",
        match len {
            Some(l) => format!("media is {} MB; the limit is {} MB", mb(l), mb(max)),
            None => format!("media is larger than the limit of {} MB", mb(max)),
        },
    )
}

/// Content type for an output file by extension.
pub fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "srt" => "application/x-subrip",
        "vtt" => "text/vtt; charset=utf-8",
        "ass" => "text/x-ssa; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

/// Key reported for an upload: the given key, else the URL path (path-style R2 URLs include the
/// bucket as the first segment, so the app should send `upload_key`).
pub fn key_for(t: &UploadTarget) -> String {
    if let Some(k) = t.key.as_ref().filter(|k| !k.is_empty()) {
        return k.clone();
    }
    let no_q = t.url.split(['?', '#']).next().unwrap_or("");
    let path = no_q
        .split_once("://")
        .and_then(|(_, r)| r.split_once('/'))
        .map(|(_, p)| p)
        .unwrap_or("");
    path.to_string()
}

/// PUT `file` to the presigned URL (3 attempts, 1 s / 3 s back-off on network errors and 5xx).
pub fn upload(
    t: &UploadTarget,
    file: &Path,
    cfg: &FetchConfig,
) -> Result<UploadResult, RemoteError> {
    check_url(&t.url, cfg.allow_private)
        .map_err(|e| RemoteError::new("upload_failed", e.message))?;
    let ct = t
        .content_type
        .clone()
        .unwrap_or_else(|| content_type_for(file).to_string());
    let bytes = std::fs::metadata(file)
        .map_err(|e| RemoteError::new("upload_failed", format!("output missing: {e}")))?
        .len();
    let a = agent(cfg);
    let mut last = RemoteError::new("upload_failed", "not attempted");
    for (i, wait) in [0u64, 1, 3].iter().enumerate() {
        if *wait > 0 {
            std::thread::sleep(Duration::from_secs(*wait));
        }
        let f = std::fs::File::open(file)
            .map_err(|e| RemoteError::new("upload_failed", format!("output: {e}")))?;
        match a.put(&t.url).header("content-type", &ct).send(f) {
            Ok(r) => {
                let st = r.status().as_u16();
                if (200..300).contains(&st) {
                    let etag = r
                        .headers()
                        .get("etag")
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_string);
                    return Ok(UploadResult {
                        key: key_for(t),
                        bytes,
                        content_type: ct,
                        etag,
                    });
                }
                last = RemoteError::new(
                    "upload_failed",
                    format!(
                        "upload {} returned HTTP {st} (attempt {})",
                        redact(&t.url),
                        i + 1
                    ),
                );
                if st < 500 && st != 429 {
                    break; // 4xx (expired/wrong signature) will not fix itself
                }
            }
            Err(e) => {
                last = map_ureq(e, "upload", &t.url);
                if last.code == "media_url_blocked" {
                    break;
                }
                last.code = "upload_failed";
            }
        }
    }
    Err(last)
}

/// Download every URL in `urls` (key → URL) sharing one byte budget. Returns key → temp file.
pub fn fetch_all(
    urls: &HashMap<String, String>,
    dir: &Path,
    stem: &str,
    mut budget: u64,
    cfg: &FetchConfig,
) -> Result<HashMap<String, TempMedia>, RemoteError> {
    let mut out = HashMap::new();
    let mut keys: Vec<_> = urls.keys().collect();
    keys.sort();
    for (i, k) in keys.into_iter().enumerate() {
        let t = fetch(&urls[k], dir, &format!("{stem}-{i}"), budget, cfg)?;
        budget = budget.saturating_sub(t.bytes);
        out.insert(k.clone(), t);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ranges_refused() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.1.1",
            "172.16.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
            "::ffff:127.0.0.1",
            "64:ff9b::a00:1",
        ] {
            assert!(!ip_is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "1.1.1.1", "104.18.0.1", "2606:4700::1111"] {
            assert!(ip_is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn url_checks() {
        assert_eq!(
            check_url("ftp://x/y.mp4", true).unwrap_err().code,
            "media_url_invalid"
        );
        assert_eq!(
            check_url("http://example.com/a.mp4", false)
                .unwrap_err()
                .code,
            "media_url_invalid"
        );
        assert_eq!(
            check_url("https://user:pw@example.com/a.mp4", false)
                .unwrap_err()
                .code,
            "media_url_invalid"
        );
        for u in [
            "https://127.0.0.1/a.mp4",
            "https://169.254.169.254/latest/meta-data",
            "https://[::1]:8443/a",
            "https://localhost/a.mp4",
            "https://printer.local/a",
        ] {
            assert_eq!(
                check_url(u, false).unwrap_err().code,
                "media_url_blocked",
                "{u}"
            );
        }
        assert!(check_url(
            "https://acct.r2.cloudflarestorage.com/b/k.mp4?X-Amz-Signature=1",
            false
        )
        .is_ok());
        assert!(check_url("http://127.0.0.1:9/x.mp4", true).is_ok());
    }

    #[test]
    fn redaction_and_keys() {
        assert_eq!(
            redact("https://u:p@h.example/b/k.mp4?X-Amz-Signature=secret"),
            "https://h.example/b/k.mp4"
        );
        assert!(!redact("https://h/x?sig=abc").contains("abc"));
        let t = UploadTarget {
            url: "https://h/bucket/renders/a.mp4?X-Amz-Signature=s".into(),
            key: None,
            content_type: None,
        };
        assert_eq!(key_for(&t), "bucket/renders/a.mp4");
        let t2 = UploadTarget {
            key: Some("renders/a.mp4".into()),
            ..t
        };
        assert_eq!(key_for(&t2), "renders/a.mp4");
    }

    #[test]
    fn caps_and_types() {
        let c = FetchConfig {
            max_bytes: 100,
            ..FetchConfig::default()
        };
        assert_eq!(c.cap(None), 100);
        assert_eq!(c.cap(Some(50)), 50);
        assert_eq!(c.cap(Some(500)), 100);
        assert_eq!(c.cap(Some(0)), 100);
        for ok in [
            "",
            "video/mp4",
            "audio/wav",
            "application/octet-stream",
            "binary/octet-stream",
        ] {
            assert!(content_type_ok(ok), "{ok}");
        }
        for bad in [
            "text/html",
            "application/json",
            "application/xml",
            "image/png",
        ] {
            assert!(!content_type_ok(bad), "{bad}");
        }
    }
}
