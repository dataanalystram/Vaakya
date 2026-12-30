//! Minimal blocking HTTP client over ureq with provider-aware error mapping,
//! plus a multipart/form-data builder.

use crate::ProviderError;
use serde_json::Value;
use std::time::Duration;

pub struct Http {
    /// Honours HTTP(S)_PROXY from the environment (hosted providers).
    agent: ureq::Agent,
    /// No proxy: local servers (Ollama, LM Studio, whisper.cpp, LAN boxes).
    direct: ureq::Agent,
    provider: String,
}

/// Loopback / private-network / `.local` hosts never go through a proxy.
pub fn is_local_url(url: &str) -> bool {
    let rest = url.split_once("://").map(|x| x.1).unwrap_or(url);
    let hostport = rest.split(['/', '?']).next().unwrap_or("");
    let host = if let Some(h) = hostport.strip_prefix('[') {
        h.split(']').next().unwrap_or("")
    } else {
        hostport.rsplit_once(':').map(|x| x.0).unwrap_or(hostport)
    }
    .to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") {
        return true;
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_unspecified(),
            std::net::IpAddr::V6(v) => v.is_loopback() || v.is_unspecified(),
        };
    }
    false
}

pub struct Resp {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Resp {
    pub fn json(&self, provider: &str) -> Result<Value, ProviderError> {
        serde_json::from_slice(&self.body).map_err(|e| {
            ProviderError::parse(provider, format!("not JSON ({e}): {}", snippet(&self.body)))
        })
    }
}

fn snippet(b: &[u8]) -> String {
    let s = String::from_utf8_lossy(b);
    s.chars().take(300).collect()
}

/// Max response body (TTS audio can be large).
const MAX_BODY: u64 = 200 * 1024 * 1024;

impl Http {
    pub fn new(provider: &str, timeout: Duration) -> Self {
        let cfg = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build();
        let direct = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .proxy(None)
            .build();
        Self {
            agent: ureq::Agent::new_with_config(cfg),
            direct: ureq::Agent::new_with_config(direct),
            provider: provider.to_string(),
        }
    }

    fn agent_for(&self, url: &str) -> &ureq::Agent {
        if is_local_url(url) {
            &self.direct
        } else {
            &self.agent
        }
    }

    fn finish(
        &self,
        r: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Resp, ProviderError> {
        let resp = r.map_err(|e| ProviderError::Network {
            provider: self.provider.clone(),
            msg: e.to_string(),
        })?;
        let status = resp.status().as_u16();
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let body = resp
            .into_body()
            .with_config()
            .limit(MAX_BODY)
            .read_to_vec()
            .map_err(|e| ProviderError::Network {
                provider: self.provider.clone(),
                msg: e.to_string(),
            })?;
        let p = self.provider.clone();
        match status {
            200..=299 => Ok(Resp {
                status,
                content_type,
                body,
            }),
            401 | 403 => Err(ProviderError::Auth {
                provider: p,
                status,
            }),
            429 => Err(ProviderError::RateLimited { provider: p }),
            _ => Err(ProviderError::Http {
                provider: p,
                status,
                body: snippet(&body),
            }),
        }
    }

    pub fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<Resp, ProviderError> {
        let mut rb = self.agent_for(url).get(url);
        for (k, v) in headers {
            rb = rb.header(*k, *v);
        }
        self.finish(rb.call())
    }

    pub fn post(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        content_type: &str,
        body: &[u8],
    ) -> Result<Resp, ProviderError> {
        let mut rb = self
            .agent_for(url)
            .post(url)
            .header("content-type", content_type);
        for (k, v) in headers {
            rb = rb.header(*k, *v);
        }
        self.finish(rb.send(body))
    }

    pub fn post_json(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        body: &Value,
    ) -> Result<Resp, ProviderError> {
        let b = serde_json::to_vec(body).expect("json");
        self.post(url, headers, "application/json", &b)
    }

    pub fn post_form(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        form: Multipart,
    ) -> Result<Resp, ProviderError> {
        let (ct, body) = form.finish();
        self.post(url, headers, &ct, &body)
    }
}

/// multipart/form-data body builder.
pub struct Multipart {
    boundary: String,
    body: Vec<u8>,
}

impl Default for Multipart {
    fn default() -> Self {
        Self::new()
    }
}

impl Multipart {
    pub fn new() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        Self {
            boundary: format!("----vaakya{n:x}"),
            body: vec![],
        }
    }

    pub fn text(mut self, name: &str, value: &str) -> Self {
        self.body.extend_from_slice(
            format!(
                "--{}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n",
                self.boundary
            )
            .as_bytes(),
        );
        self
    }

    pub fn file(mut self, name: &str, filename: &str, mime: &str, data: &[u8]) -> Self {
        self.body.extend_from_slice(
            format!(
                "--{}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\nContent-Type: {mime}\r\n\r\n",
                self.boundary
            )
            .as_bytes(),
        );
        self.body.extend_from_slice(data);
        self.body.extend_from_slice(b"\r\n");
        self
    }

    pub fn finish(mut self) -> (String, Vec<u8>) {
        self.body
            .extend_from_slice(format!("--{}--\r\n", self.boundary).as_bytes());
        (
            format!("multipart/form-data; boundary={}", self.boundary),
            self.body,
        )
    }
}

/// Timeout for a transcription request: generous, scales with audio length.
pub fn asr_timeout(audio_secs: f64) -> Duration {
    Duration::from_secs(60 + (audio_secs * 0.5) as u64).min(Duration::from_secs(1800))
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_urls_bypass_proxy() {
        use super::is_local_url as l;
        assert!(l("http://127.0.0.1:8080/inference"));
        assert!(l("http://localhost:11434/v1"));
        assert!(l("http://192.168.1.20:1234/v1"));
        assert!(l("http://[::1]:8000/v1"));
        assert!(l("http://studio.local/v1"));
        assert!(!l("https://api.groq.com/openai/v1"));
        assert!(!l("https://8.8.8.8/x"));
    }
}
