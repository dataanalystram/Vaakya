//! Streamable HTTP transport (MCP 2025-06-18) on one endpoint, `/mcp`.
//!
//! * `POST /mcp` — one JSON-RPC message per request. Requests get `application/json` replies;
//!   notifications and responses get `202 Accepted`. `initialize` creates a session and returns
//!   `Mcp-Session-Id`; every later request must send it (400 if missing, 404 if unknown/expired).
//! * `GET /mcp` — 405: this server never pushes server-initiated messages.
//! * `DELETE /mcp` — ends the session.
//!
//! Auth: every request carries the user's Vaakya personal API key as `Authorization: Bearer vk_…`.
//! The key is checked against the Vaakya API at `initialize`, sessions are bound to the key that
//! opened them, and the key is only ever sent to the configured Vaakya API. Browser `Origin`s
//! are refused unless allow-listed (DNS-rebinding protection).

use crate::api::{key_looks_valid, VaakyaClient};
use crate::protocol::{
    error_response, kind_of, Kind, Server, Session, INVALID_REQUEST, PARSE_ERROR,
    SUPPORTED_VERSIONS,
};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Vaakya app base URL (`https://app.example.com` or `…/api`).
    pub api_url: String,
    /// Exact `Origin` values allowed (e.g. `https://claude.ai`). Requests without `Origin` are allowed.
    pub allowed_origins: Vec<String>,
    /// Check the key with the Vaakya API during `initialize` (on in production).
    pub verify_key_on_initialize: bool,
    pub max_sessions: usize,
    pub session_idle: Duration,
}

impl HttpConfig {
    pub fn new(api_url: &str) -> Self {
        Self {
            api_url: api_url.to_string(),
            allowed_origins: vec![],
            verify_key_on_initialize: true,
            max_sessions: 10_000,
            session_idle: Duration::from_secs(12 * 3600),
        }
    }
}

struct Entry {
    session: Arc<Session>,
    key: String,
    last: Instant,
}

pub struct HttpState {
    server: Arc<Server>,
    cfg: HttpConfig,
    sessions: Mutex<HashMap<String, Entry>>,
}

pub fn router(server: Arc<Server>, cfg: HttpConfig) -> Router {
    let st = Arc::new(HttpState {
        server,
        cfg,
        sessions: Mutex::new(HashMap::new()),
    });
    Router::new()
        .route("/mcp", post(post_mcp).get(get_mcp).delete(delete_mcp))
        .route("/health", get(|| async { "ok" }))
        .layer(DefaultBodyLimit::max(1 << 20))
        .with_state(st)
}

fn rpc_error(status: StatusCode, code: i64, msg: &str) -> Response {
    (status, axum::Json(error_response(Value::Null, code, msg))).into_response()
}

fn unauthorized(msg: &str) -> Response {
    let mut r = rpc_error(StatusCode::UNAUTHORIZED, -32001, msg);
    r.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Bearer realm=\"vaakya\", error=\"invalid_token\""),
    );
    r
}

fn bearer(h: &HeaderMap) -> Option<String> {
    let v = h.get(header::AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, rest) = v.split_once(' ')?;
    scheme
        .eq_ignore_ascii_case("bearer")
        .then(|| rest.trim().to_string())
}

fn ct_eq(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

impl HttpState {
    fn origin_rejected(&self, h: &HeaderMap) -> Option<Response> {
        let o = h.get(header::ORIGIN)?.to_str().unwrap_or("");
        if self.cfg.allowed_origins.iter().any(|a| a == o) {
            None
        } else {
            Some(rpc_error(
                StatusCode::FORBIDDEN,
                INVALID_REQUEST,
                "Origin not allowed",
            ))
        }
    }

    fn session_for(&self, h: &HeaderMap, key: &str) -> Result<Arc<Session>, Response> {
        let Some(sid) = h.get("mcp-session-id").and_then(|v| v.to_str().ok()) else {
            return Err(rpc_error(
                StatusCode::BAD_REQUEST,
                INVALID_REQUEST,
                "Missing Mcp-Session-Id header (send initialize first)",
            ));
        };
        let mut map = self.sessions.lock().expect("sessions");
        let idle = self.cfg.session_idle;
        let Some(e) = map.get_mut(sid).filter(|e| e.last.elapsed() < idle) else {
            map.remove(sid);
            return Err(rpc_error(
                StatusCode::NOT_FOUND,
                INVALID_REQUEST,
                "Session not found or expired; initialize a new session",
            ));
        };
        if !ct_eq(&e.key, key) {
            return Err(rpc_error(
                StatusCode::FORBIDDEN,
                INVALID_REQUEST,
                "This session was opened with a different API key",
            ));
        }
        e.last = Instant::now();
        Ok(e.session.clone())
    }

    fn insert(&self, session: Arc<Session>, key: String) -> String {
        let id = uuid::Uuid::new_v4().simple().to_string();
        let mut map = self.sessions.lock().expect("sessions");
        let idle = self.cfg.session_idle;
        map.retain(|_, e| e.last.elapsed() < idle);
        while map.len() >= self.cfg.max_sessions {
            let oldest = map
                .iter()
                .min_by_key(|(_, e)| e.last)
                .map(|(k, _)| k.clone());
            match oldest {
                Some(k) => map.remove(&k),
                None => break,
            };
        }
        map.insert(
            id.clone(),
            Entry {
                session,
                key,
                last: Instant::now(),
            },
        );
        id
    }
}

async fn post_mcp(State(st): State<Arc<HttpState>>, headers: HeaderMap, body: Bytes) -> Response {
    if let Some(r) = st.origin_rejected(&headers) {
        return r;
    }
    let Some(key) = bearer(&headers) else {
        return unauthorized(
            "Missing API key: send Authorization: Bearer <your Vaakya personal API key>",
        );
    };
    if !key_looks_valid(&key) {
        return unauthorized("That is not a Vaakya personal API key (they start with vk_)");
    }
    if let Some(v) = headers
        .get("mcp-protocol-version")
        .and_then(|v| v.to_str().ok())
    {
        if !SUPPORTED_VERSIONS.contains(&v) {
            return rpc_error(
                StatusCode::BAD_REQUEST,
                INVALID_REQUEST,
                &format!("Unsupported MCP-Protocol-Version {v}"),
            );
        }
    }
    if let Some(acc) = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()) {
        if !(acc.contains("application/json")
            || acc.contains("text/event-stream")
            || acc.contains("*/*"))
        {
            return rpc_error(
                StatusCode::NOT_ACCEPTABLE,
                INVALID_REQUEST,
                "Accept must include application/json",
            );
        }
    }
    let msg: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return rpc_error(
                StatusCode::BAD_REQUEST,
                PARSE_ERROR,
                &format!("Parse error: {e}"),
            )
        }
    };
    if msg.is_array() {
        return rpc_error(
            StatusCode::BAD_REQUEST,
            INVALID_REQUEST,
            "JSON-RPC batches are not supported (MCP 2025-06-18)",
        );
    }
    let kind = kind_of(&msg);

    if msg.get("method").and_then(Value::as_str) == Some("initialize") {
        if !matches!(kind, Kind::Request) {
            return rpc_error(
                StatusCode::BAD_REQUEST,
                INVALID_REQUEST,
                "initialize must be a request",
            );
        }
        let client = VaakyaClient::new(&st.cfg.api_url, &key);
        if st.cfg.verify_key_on_initialize {
            let c2 = client.clone();
            match tokio::task::spawn_blocking(move || c2.whoami()).await {
                Ok(Err(e)) if e.status == 401 || e.status == 403 => {
                    return unauthorized(&e.message)
                }
                Ok(Err(e)) if e.status == 0 || e.status >= 500 => {
                    return rpc_error(StatusCode::BAD_GATEWAY, -32603, &e.message)
                }
                Err(_) => {
                    return rpc_error(StatusCode::INTERNAL_SERVER_ERROR, -32603, "internal error")
                }
                _ => {}
            }
        }
        let session = Arc::new(Session::new(client));
        let reply = st.server.handle(&session, &msg).unwrap_or(Value::Null);
        if reply.get("error").is_some() {
            return (StatusCode::OK, axum::Json(reply)).into_response();
        }
        let sid = st.insert(session, key);
        let mut r = (StatusCode::OK, axum::Json(reply)).into_response();
        r.headers_mut().insert(
            "mcp-session-id",
            HeaderValue::from_str(&sid).expect("uuid header"),
        );
        return r;
    }

    let session = match st.session_for(&headers, &key) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match kind {
        Kind::Invalid => (
            StatusCode::BAD_REQUEST,
            axum::Json(st.server.handle(&session, &msg).unwrap_or(Value::Null)),
        )
            .into_response(),
        Kind::Notification | Kind::Response => {
            st.server.handle(&session, &msg);
            StatusCode::ACCEPTED.into_response()
        }
        Kind::Request => {
            let server = st.server.clone();
            match tokio::task::spawn_blocking(move || server.handle(&session, &msg)).await {
                Ok(Some(reply)) => (StatusCode::OK, axum::Json(reply)).into_response(),
                Ok(None) => StatusCode::ACCEPTED.into_response(),
                Err(_) => rpc_error(StatusCode::INTERNAL_SERVER_ERROR, -32603, "internal error"),
            }
        }
    }
}

async fn get_mcp() -> Response {
    let mut r = (StatusCode::METHOD_NOT_ALLOWED, axum::Json(json!({ "error": "This server does not offer a server-to-client event stream; use POST." }))).into_response();
    r.headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("POST, DELETE"));
    r
}

async fn delete_mcp(State(st): State<Arc<HttpState>>, headers: HeaderMap) -> Response {
    if let Some(r) = st.origin_rejected(&headers) {
        return r;
    }
    let Some(key) = bearer(&headers) else {
        return unauthorized("Missing API key");
    };
    if let Err(r) = st.session_for(&headers, &key) {
        return r;
    }
    if let Some(sid) = headers.get("mcp-session-id").and_then(|v| v.to_str().ok()) {
        st.sessions.lock().expect("sessions").remove(sid);
    }
    StatusCode::NO_CONTENT.into_response()
}
