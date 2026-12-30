//! Downloads a direct media URL into a temp file for `create_project_from_url`.
//!
//! Guard rails: http(s) only; hosts that resolve to loopback/private/link-local/CGNAT/ULA addresses
//! are refused unless the operator allows them (the HTTP transport may run on Vaakya's servers, so
//! this blocks server-side request forgery); every redirect hop is re-checked; size is capped; HTML
//! pages (YouTube/Instagram links etc.) are refused with a clear message instead of being uploaded.

use std::io::{Read, Write};
use std::net::{IpAddr, ToSocketAddrs};
use std::time::Duration;

pub struct Downloaded {
    pub file: tempfile::NamedTempFile,
    pub size: u64,
    pub mime: String,
    pub filename: String,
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
                || (s[0] == 0x2001 && s[1] == 0x0db8)) // documentation
        }
    }
}

/// Validates scheme and resolves the host; refuses non-public addresses unless `allow_private`.
pub fn check_url(url: &str, allow_private: bool) -> Result<(), String> {
    let uri: ureq::http::Uri = url.parse().map_err(|_| format!("Not a valid URL: {url}"))?;
    let scheme = uri.scheme_str().unwrap_or("");
    if scheme != "http" && scheme != "https" {
        return Err("Only http:// and https:// links can be imported.".into());
    }
    let host = uri.host().ok_or("The link has no host name.")?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let port = uri
        .port_u16()
        .unwrap_or(if scheme == "https" { 443 } else { 80 });
    let addrs: Vec<_> = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("Could not resolve {host}: {e}"))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("Could not resolve {host}"));
    }
    if !allow_private && addrs.iter().any(|a| !ip_is_public(a.ip())) {
        return Err(format!("{host} points to a private or local network address; only public links can be imported."));
    }
    Ok(())
}

fn ext_for(mime: &str) -> Option<&'static str> {
    Some(match mime {
        "video/mp4" | "application/mp4" => "mp4",
        "video/quicktime" => "mov",
        "video/webm" => "webm",
        "video/x-matroska" => "mkv",
        "audio/mpeg" => "mp3",
        "audio/mp4" | "audio/x-m4a" | "audio/aac" => "m4a",
        "audio/wav" | "audio/x-wav" | "audio/wave" => "wav",
        "audio/ogg" => "ogg",
        "audio/flac" => "flac",
        _ => return None,
    })
}

const MEDIA_EXT: &[&str] = &[
    "mp4", "mov", "m4v", "webm", "mkv", "avi", "mp3", "m4a", "aac", "wav", "ogg", "opus", "flac",
];

fn mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "m4a" | "aac" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}

fn safe_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let decoded = base.split(['?', '#']).next().unwrap_or("");
    let s: String = decoded
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let s = s.trim_matches(['-', '.']).to_string();
    s.chars().take(120).collect()
}

fn filename_from_disposition(cd: &str) -> Option<String> {
    cd.split(';')
        .map(str::trim)
        .find_map(|p| p.strip_prefix("filename="))
        .map(|f| f.trim_matches('"').to_string())
}

/// Downloads `url` (following up to 5 checked redirects) into a temp file.
pub fn download(
    url: &str,
    allow_private: bool,
    max_bytes: u64,
    timeout: Duration,
) -> Result<Downloaded, String> {
    let agent = crate::api::agent(timeout, 0);
    let mut current = url.to_string();
    let mut resp = None;
    for _ in 0..6 {
        check_url(&current, allow_private)?;
        let r = agent
            .get(&current)
            .call()
            .map_err(|e| format!("Download failed: {e}"))?;
        let st = r.status().as_u16();
        if (300..400).contains(&st) {
            let loc = r
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or("Redirect without a location")?;
            current = if loc.starts_with("http://") || loc.starts_with("https://") {
                loc.to_string()
            } else {
                let uri: ureq::http::Uri = current.parse().map_err(|_| "bad redirect")?;
                let origin = format!(
                    "{}://{}",
                    uri.scheme_str().unwrap_or("https"),
                    uri.authority().map(|a| a.as_str()).unwrap_or("")
                );
                if loc.starts_with('/') {
                    format!("{origin}{loc}")
                } else {
                    return Err("Unsupported relative redirect".into());
                }
            };
            continue;
        }
        if !(200..300).contains(&st) {
            return Err(format!("The link returned HTTP {st}; it must be a direct, publicly downloadable video or audio file."));
        }
        resp = Some(r);
        break;
    }
    let mut r = resp.ok_or("Too many redirects")?;
    let ctype = r
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if ctype.starts_with("text/") || ctype.contains("html") || ctype.contains("json") {
        return Err(format!(
            "That link is a web page ({ctype}), not a media file. Use a direct link to an .mp4/.mov/.mp3/.wav file (page links from YouTube, Instagram etc. are not supported)."
        ));
    }
    if let Some(len) = r
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
    {
        if len > max_bytes {
            return Err(format!(
                "The file is {} MB; the import limit is {} MB.",
                len >> 20,
                max_bytes >> 20
            ));
        }
    }
    let disp = r
        .headers()
        .get("content-disposition")
        .and_then(|v| v.to_str().ok())
        .and_then(filename_from_disposition);
    let mut filename = safe_name(&disp.unwrap_or_else(|| current.clone()));
    let ext = filename
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    let ext_ok = MEDIA_EXT.contains(&ext.as_str());
    let mime_ok =
        ctype.starts_with("video/") || ctype.starts_with("audio/") || ctype == "application/mp4";
    if !mime_ok && !ext_ok {
        return Err(format!(
            "That link does not look like a video or audio file (type '{}').",
            if ctype.is_empty() { "unknown" } else { &ctype }
        ));
    }
    if !ext_ok {
        let e = ext_for(&ctype).unwrap_or("mp4");
        if filename.is_empty() {
            filename = "imported".into();
        }
        filename = format!("{filename}.{e}");
    }
    let mime = if mime_ok {
        ctype.clone()
    } else {
        mime_for_ext(&ext).to_string()
    };

    let mut file = tempfile::NamedTempFile::new().map_err(|e| format!("No temp space: {e}"))?;
    let mut reader = r
        .body_mut()
        .with_config()
        .limit(max_bytes.saturating_add(1))
        .reader();
    let mut buf = vec![0u8; 1 << 20];
    let mut size: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| {
            if e.to_string().to_ascii_lowercase().contains("limit") {
                format!(
                    "The file is larger than the import limit of {} MB.",
                    max_bytes >> 20
                )
            } else {
                format!("Download interrupted: {e}")
            }
        })?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > max_bytes {
            return Err(format!(
                "The file is larger than the import limit of {} MB.",
                max_bytes >> 20
            ));
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Could not save the download: {e}"))?;
    }
    if size == 0 {
        return Err("The link returned an empty file.".into());
    }
    file.flush().map_err(|e| e.to_string())?;
    Ok(Downloaded {
        file,
        size,
        mime,
        filename,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ranges() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.1.1",
            "172.16.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(!ip_is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "1.1.1.1", "2606:4700::1111"] {
            assert!(ip_is_public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn url_checks() {
        assert!(check_url("ftp://x/y.mp4", true).is_err());
        assert!(check_url("http://127.0.0.1:9/x.mp4", false)
            .unwrap_err()
            .contains("private"));
        assert!(check_url("http://127.0.0.1:9/x.mp4", true).is_ok());
    }

    #[test]
    fn names() {
        assert_eq!(
            safe_name("https://x.y/a/My Clip (1).mp4?sig=abc"),
            "My-Clip--1-.mp4"
        );
        assert_eq!(
            filename_from_disposition("attachment; filename=\"talk.mov\"").as_deref(),
            Some("talk.mov")
        );
    }
}
