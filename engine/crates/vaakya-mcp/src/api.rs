//! Blocking client for the Vaakya app API (Payload, `<app>/api/...`).
//!
//! Every call carries the user's personal API key (`Authorization: Bearer vk_<prefix>_<secret>`).
//! Payload authenticates the key, applies the user's plan (Free keys are read-only) and proxies
//! engine work to the Rust engine. Nothing here talks to the engine directly.

use serde_json::{json, Value};
use std::time::Duration;

/// An HTTP-level failure from the Vaakya API, already turned into words a person can act on.
#[derive(Debug, Clone)]
pub struct ApiError {
    /// HTTP status, or 0 when the request never got an answer (network, DNS, TLS, timeout).
    pub status: u16,
    pub message: String,
    /// The API said an upgrade would unlock this (`{"upgrade": true}`).
    pub upgrade: bool,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.status == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "{} (HTTP {})", self.message, self.status)
        }
    }
}

impl std::error::Error for ApiError {}

impl ApiError {
    pub fn is_auth(&self) -> bool {
        self.status == 401
    }
}

/// Checks the shape of a personal API key without contacting the API (`vk_<12 hex>_<20–64 url-safe>`).
pub fn key_looks_valid(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("vk_") else {
        return false;
    };
    let Some((prefix, secret)) = rest.split_once('_') else {
        return false;
    };
    prefix.len() == 12
        && prefix
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && (20..=64).contains(&secret.len())
        && secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

const MAX_JSON_BYTES: u64 = 32 << 20;

#[derive(Clone)]
pub struct VaakyaClient {
    api_root: String,
    key: String,
    agent: ureq::Agent,
}

impl std::fmt::Debug for VaakyaClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // never print the key
        f.debug_struct("VaakyaClient")
            .field("api_root", &self.api_root)
            .finish_non_exhaustive()
    }
}

/// `https://app.example.com` → `https://app.example.com/api`; a URL already ending in `/api` is kept.
pub fn normalise_api_root(base: &str) -> String {
    let b = base.trim().trim_end_matches('/');
    if b.ends_with("/api") {
        b.to_string()
    } else {
        format!("{b}/api")
    }
}

pub(crate) fn agent(timeout: Duration, max_redirects: u32) -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .max_redirects(max_redirects)
        .user_agent(concat!("vaakya-mcp/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

type Resp = ureq::http::Response<ureq::Body>;

impl VaakyaClient {
    pub fn new(base_url: &str, key: &str) -> Self {
        Self::with_timeout(base_url, key, Duration::from_secs(120))
    }

    pub fn with_timeout(base_url: &str, key: &str, timeout: Duration) -> Self {
        Self {
            api_root: normalise_api_root(base_url),
            key: key.trim().to_string(),
            agent: agent(timeout, 5),
        }
    }

    pub fn api_root(&self) -> &str {
        &self.api_root
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.api_root, path.trim_start_matches('/'))
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.key)
    }

    fn transport_err(e: ureq::Error) -> ApiError {
        ApiError {
            status: 0,
            message: format!("Could not reach the Vaakya API: {e}"),
            upgrade: false,
        }
    }

    /// Turns a non-2xx response into an ApiError with the API's own message.
    fn check(mut r: Resp) -> Result<Resp, ApiError> {
        let status = r.status().as_u16();
        if (200..300).contains(&status) {
            return Ok(r);
        }
        let text = r
            .body_mut()
            .with_config()
            .limit(1 << 20)
            .read_to_string()
            .unwrap_or_default();
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let api_msg = v
            .get("error")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                v.get("errors")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(|e| e.get("message"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .or_else(|| v.get("message").and_then(Value::as_str).map(str::to_string));
        let upgrade = v.get("upgrade").and_then(Value::as_bool).unwrap_or(false);
        let message = match (status, api_msg) {
            (401, m) => format!(
                "Vaakya did not accept this API key{}. Create a new personal API key in Vaakya → Settings → API keys and update your MCP client config.",
                m.map(|m| format!(" ({m})")).unwrap_or_default()
            ),
            (403, Some(m)) => m,
            (403, None) => "This API key is not allowed to do that (Free plan keys are read-only).".into(),
            (_, Some(m)) => m,
            (s, None) if text.trim().is_empty() || text.trim_start().starts_with('<') => format!("Vaakya API returned HTTP {s}"),
            (_, None) => text.chars().take(300).collect(),
        };
        Err(ApiError {
            status,
            message,
            upgrade,
        })
    }

    fn read_json(mut r: Resp) -> Result<Value, ApiError> {
        let text = r
            .body_mut()
            .with_config()
            .limit(MAX_JSON_BYTES)
            .read_to_string()
            .map_err(|e| ApiError {
                status: 0,
                message: format!("Could not read the Vaakya API response: {e}"),
                upgrade: false,
            })?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|e| ApiError {
            status: 0,
            message: format!("Vaakya API sent a response that is not JSON: {e}"),
            upgrade: false,
        })
    }

    fn read_text(mut r: Resp) -> Result<String, ApiError> {
        r.body_mut()
            .with_config()
            .limit(MAX_JSON_BYTES)
            .read_to_string()
            .map_err(|e| ApiError {
                status: 0,
                message: format!("Could not read the Vaakya API response: {e}"),
                upgrade: false,
            })
    }

    pub fn get(&self, path: &str) -> Result<Value, ApiError> {
        let r = self
            .agent
            .get(&self.url(path))
            .header("authorization", &self.auth())
            .header("accept", "application/json")
            .call();
        Self::read_json(Self::check(r.map_err(Self::transport_err)?)?)
    }

    pub fn delete(&self, path: &str) -> Result<Value, ApiError> {
        let r = self
            .agent
            .delete(&self.url(path))
            .header("authorization", &self.auth())
            .call();
        Self::read_json(Self::check(r.map_err(Self::transport_err)?)?)
    }

    fn send(&self, method: &str, path: &str, body: &Value) -> Result<Resp, ApiError> {
        let url = self.url(path);
        let req = match method {
            "POST" => self.agent.post(&url),
            "PATCH" => self.agent.patch(&url),
            "PUT" => self.agent.put(&url),
            _ => unreachable!("method {method}"),
        };
        let r = req
            .header("authorization", &self.auth())
            .header("accept", "application/json")
            .send_json(body);
        Self::check(r.map_err(Self::transport_err)?)
    }

    pub fn post(&self, path: &str, body: &Value) -> Result<Value, ApiError> {
        Self::read_json(self.send("POST", path, body)?)
    }

    pub fn post_text(&self, path: &str, body: &Value) -> Result<String, ApiError> {
        Self::read_text(self.send("POST", path, body)?)
    }

    pub fn patch(&self, path: &str, body: &Value) -> Result<Value, ApiError> {
        Self::read_json(self.send("PATCH", path, body)?)
    }

    /// Raw bytes to an API path (upload parts through the app server).
    pub fn put_bytes(&self, path: &str, bytes: &[u8]) -> Result<Value, ApiError> {
        let r = self
            .agent
            .put(&self.url(path))
            .header("authorization", &self.auth())
            .header("content-type", "application/octet-stream")
            .send(bytes);
        Self::read_json(Self::check(r.map_err(Self::transport_err)?)?)
    }

    /// Bytes to a presigned storage URL (direct-to-R2 parts). No Vaakya auth header: the URL is the credential.
    pub fn put_presigned(&self, url: &str, bytes: &[u8]) -> Result<(), ApiError> {
        let r = self
            .agent
            .put(url)
            .send(bytes)
            .map_err(Self::transport_err)?;
        let status = r.status().as_u16();
        if (200..300).contains(&status) {
            Ok(())
        } else {
            Err(ApiError {
                status,
                message: "Storage refused an upload part".into(),
                upgrade: false,
            })
        }
    }

    /// Cheap authenticated call used to check a key (HTTP transport initialize).
    pub fn whoami(&self) -> Result<Value, ApiError> {
        self.get("me/summary")
    }
}

/// `{"doc": {...}}` (Payload REST create/update) → the doc; anything else unchanged.
pub fn unwrap_doc(v: Value) -> Value {
    match v {
        Value::Object(mut m) if m.contains_key("doc") => m.remove("doc").unwrap_or(Value::Null),
        other => other,
    }
}

/// Percent-encodes one query value.
pub fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A JSON error body for transports (never includes the key).
pub fn error_json(e: &ApiError) -> Value {
    json!({ "status": e.status, "error": e.message, "upgrade": e.upgrade })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_shape() {
        assert!(key_looks_valid("vk_0123456789ab_abcdefghijABCDEFGHIJ_-12"));
        assert!(!key_looks_valid("vk_0123456789aZ_abcdefghijABCDEFGHIJ"));
        assert!(!key_looks_valid("vk_0123456789ab_short"));
        assert!(!key_looks_valid("sk-0123456789ab_abcdefghijABCDEFGHIJ"));
    }

    #[test]
    fn roots() {
        assert_eq!(normalise_api_root("https://a.b/"), "https://a.b/api");
        assert_eq!(normalise_api_root("https://a.b/api/"), "https://a.b/api");
        assert_eq!(enc("a b&c=é"), "a%20b%26c%3D%C3%A9");
    }
}
