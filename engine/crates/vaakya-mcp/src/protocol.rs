//! MCP over JSON-RPC 2.0: lifecycle, tools, resources and prompts. Transport-independent.

use crate::api::VaakyaClient;
use crate::{tools, Config};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// Versions we answer with as-is when a client asks for them (older clients keep working).
pub const SUPPORTED_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;
pub const RESOURCE_NOT_FOUND: i64 = -32002;

pub fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// One client connection (a stdio process, or one HTTP `Mcp-Session-Id`).
pub struct Session {
    pub client: VaakyaClient,
    initialized: AtomicBool,
    answered: AtomicBool,
    protocol: Mutex<String>,
}

impl Session {
    pub fn new(client: VaakyaClient) -> Self {
        Self {
            client,
            initialized: AtomicBool::new(false),
            answered: AtomicBool::new(false),
            protocol: Mutex::new(PROTOCOL_VERSION.to_string()),
        }
    }
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }
    pub fn protocol(&self) -> String {
        self.protocol
            .lock()
            .map(|p| p.clone())
            .unwrap_or_else(|_| PROTOCOL_VERSION.into())
    }
}

pub struct Server {
    pub cfg: Config,
}

/// What kind of JSON-RPC message a value is.
pub enum Kind {
    Request,
    Notification,
    Response,
    Invalid,
}

pub fn kind_of(msg: &Value) -> Kind {
    let Some(o) = msg.as_object() else {
        return Kind::Invalid;
    };
    if o.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Kind::Invalid;
    }
    let has_method = o.get("method").map(Value::is_string).unwrap_or(false);
    let id_ok = o
        .get("id")
        .map(|i| i.is_string() || i.is_number())
        .unwrap_or(false);
    match (has_method, o.contains_key("id")) {
        (true, true) if id_ok => Kind::Request,
        (true, false) => Kind::Notification,
        (false, true) if o.contains_key("result") || o.contains_key("error") => Kind::Response,
        _ => Kind::Invalid,
    }
}

const INSTRUCTIONS: &str = "Vaakya makes word-timed captions for videos in Indian languages and English, styles them, edits a multi-track timeline and exports videos. Typical flow: create_project_from_url (or list_projects) → transcribe → get_captions / edit_caption_words → list_styles + set_style → optional auto_trim and timeline_* edits → export → get_export_status. Transcription uses the user's captioning minutes and export uses cloud-export minutes (get_minutes shows both); confirm with the user before spending them.";

impl Server {
    pub fn new(cfg: Config) -> Self {
        Self { cfg }
    }

    /// Handles one message. Returns the response for requests, `None` for notifications/responses.
    pub fn handle(&self, s: &Session, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned().unwrap_or(Value::Null);
        match kind_of(msg) {
            Kind::Invalid => {
                return Some(error_response(
                    if id.is_string() || id.is_number() {
                        id
                    } else {
                        Value::Null
                    },
                    INVALID_REQUEST,
                    "Invalid JSON-RPC 2.0 message",
                ))
            }
            Kind::Response => return None,
            Kind::Notification => {
                if msg["method"] == "notifications/initialized" {
                    s.initialized.store(true, Ordering::SeqCst);
                }
                return None; // notifications/cancelled etc.: nothing to do (calls are short-lived)
            }
            Kind::Request => {}
        }
        let method = msg["method"].as_str().unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        if !params.is_object() {
            return Some(error_response(
                id,
                INVALID_PARAMS,
                "params must be an object",
            ));
        }
        if method != "initialize" && method != "ping" && !s.is_initialized() {
            // Lenient: some clients send requests right after the initialize response without the
            // notification. We accept once initialize has been answered.
            if !self.initialize_answered(s) {
                return Some(error_response(
                    id,
                    INVALID_REQUEST,
                    "Server not initialized: send initialize first",
                ));
            }
        }
        let r = match method {
            "initialize" => self.initialize(s, &params),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools::definitions() })),
            "tools/call" => self.tools_call(s, &params),
            "resources/list" => self.resources_list(s),
            "resources/templates/list" => Ok(json!({ "resourceTemplates": [{
                "uriTemplate": "vaakya://projects/{project_id}/captions.srt",
                "name": "project-captions-srt",
                "title": "Project captions (SRT)",
                "description": "A project's captions as an SRT subtitle file.",
                "mimeType": "application/x-subrip"
            }] })),
            "resources/read" => self.resources_read(s, &params),
            "prompts/list" => Ok(prompts_list()),
            "prompts/get" => prompts_get(&params),
            "logging/setLevel" => Ok(json!({})),
            _ => Err((METHOD_NOT_FOUND, format!("Method not found: {method}"))),
        };
        Some(match r {
            Ok(v) => ok(id, v),
            Err((code, m)) => error_response(id, code, &m),
        })
    }

    fn initialize_answered(&self, s: &Session) -> bool {
        s.initialized.load(Ordering::SeqCst) || s.answered.load(Ordering::SeqCst)
    }

    fn initialize(&self, s: &Session, params: &Value) -> Result<Value, (i64, String)> {
        let asked = params
            .get("protocolVersion")
            .and_then(Value::as_str)
            .ok_or((INVALID_PARAMS, "protocolVersion is required".to_string()))?;
        let v = if SUPPORTED_VERSIONS.contains(&asked) {
            asked
        } else {
            PROTOCOL_VERSION
        };
        if let Ok(mut p) = s.protocol.lock() {
            *p = v.to_string();
        }
        s.answered.store(true, Ordering::SeqCst);
        Ok(json!({
            "protocolVersion": v,
            "capabilities": {
                "tools": { "listChanged": false },
                "resources": { "subscribe": false, "listChanged": false },
                "prompts": { "listChanged": false }
            },
            "serverInfo": { "name": "vaakya-mcp", "title": "Vaakya", "version": env!("CARGO_PKG_VERSION") },
            "instructions": INSTRUCTIONS
        }))
    }

    fn tools_call(&self, s: &Session, params: &Value) -> Result<Value, (i64, String)> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or((INVALID_PARAMS, "name is required".to_string()))?;
        let args = params.get("arguments").cloned().unwrap_or(json!({}));
        if !args.is_object() {
            return Err((INVALID_PARAMS, "arguments must be an object".into()));
        }
        match tools::call(&s.client, &self.cfg, name, &args) {
            Some(out) => Ok(out.to_result()),
            None => Err((INVALID_PARAMS, format!("Unknown tool: {name}"))),
        }
    }

    fn resources_list(&self, s: &Session) -> Result<Value, (i64, String)> {
        let r = s
            .client
            .get("projects?depth=0&limit=50&sort=-updatedAt&where%5Bstatus%5D%5Bequals%5D=done")
            .map_err(|e| (INTERNAL_ERROR, e.to_string()))?;
        let list: Vec<Value> = r
            .get("docs")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|p| {
                let id = match &p["id"] {
                    Value::String(x) => x.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => return None,
                };
                Some(json!({
                    "uri": format!("vaakya://projects/{id}/captions.srt"),
                    "name": format!("project-{id}-captions.srt"),
                    "title": format!("{} — captions (SRT)", p["title"].as_str().unwrap_or("Untitled")),
                    "mimeType": "application/x-subrip"
                }))
            })
            .collect();
        Ok(json!({ "resources": list }))
    }

    fn resources_read(&self, s: &Session, params: &Value) -> Result<Value, (i64, String)> {
        let uri = params
            .get("uri")
            .and_then(Value::as_str)
            .ok_or((INVALID_PARAMS, "uri is required".to_string()))?;
        let id = uri
            .strip_prefix("vaakya://projects/")
            .and_then(|r| r.strip_suffix("/captions.srt"))
            .filter(|id| {
                !id.is_empty()
                    && id.len() <= 64
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            })
            .ok_or((RESOURCE_NOT_FOUND, format!("Resource not found: {uri}")))?;
        match s.client.post_text(
            &format!("engine/projects/{id}/export-captions"),
            &json!({ "format": "srt", "script": "native" }),
        ) {
            Ok(text) => Ok(
                json!({ "contents": [{ "uri": uri, "mimeType": "application/x-subrip", "text": text }] }),
            ),
            Err(e) if e.status == 404 => {
                Err((RESOURCE_NOT_FOUND, format!("Resource not found: {uri}")))
            }
            Err(e) => Err((INTERNAL_ERROR, e.to_string())),
        }
    }
}

fn prompts_list() -> Value {
    json!({ "prompts": [
        {
            "name": "caption_video",
            "title": "Caption a video",
            "description": "Import a video from a direct link, caption it in the right language and script, pick a style and export.",
            "arguments": [
                { "name": "url", "description": "Direct link to the video/audio file", "required": true },
                { "name": "language", "description": "Spoken language (ISO code, e.g. hi, ta); leave empty to auto-detect", "required": false },
                { "name": "style", "description": "Look you want, e.g. bold karaoke, minimal, regional", "required": false }
            ]
        },
        {
            "name": "proofread_captions",
            "title": "Proofread captions",
            "description": "Check a project's captions for wrong words, spelling and names, and fix them.",
            "arguments": [
                { "name": "project_id", "description": "Vaakya project id", "required": true },
                { "name": "glossary", "description": "Names or terms that must be spelled exactly", "required": false }
            ]
        }
    ] })
}

fn prompts_get(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((INVALID_PARAMS, "name is required".to_string()))?;
    let args = params.get("arguments").cloned().unwrap_or(json!({}));
    let arg = |k: &str| {
        args.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let text = match name {
        "caption_video" => {
            let url =
                arg("url").ok_or((INVALID_PARAMS, "Missing required argument: url".to_string()))?;
            format!(
                "Caption this video with Vaakya: {url}\n\n1. Call get_minutes and tell me how many captioning minutes I have.\n2. Call create_project_from_url with the link{}.\n3. Ask me before spending minutes, then call transcribe with wait_seconds=120{}.\n4. Show me the first 40 words from get_captions (json) and fix obvious mistakes with edit_caption_words after I agree.\n5. Call list_styles{} and suggest three styles; apply my pick with set_style.\n6. Ask before exporting; then call export (mp4, 1080p, 30 fps) and poll get_export_status until it is done.",
                arg("language").map(|l| format!(" and language={l}")).unwrap_or_default(),
                arg("language").map(|l| format!(" (language={l})")).unwrap_or_default(),
                arg("style").map(|s| format!(" with query \"{s}\"")).unwrap_or_default()
            )
        }
        "proofread_captions" => {
            let pid = arg("project_id").ok_or((
                INVALID_PARAMS,
                "Missing required argument: project_id".to_string(),
            ))?;
            format!(
                "Proofread the captions of Vaakya project {pid}.\n\nRead every word with get_captions (format json, page with offset). List the words you think are wrong with their index, current text and your fix. Keep the language and script as they are (do not translate or transliterate).{}\nAfter I approve, apply the fixes with one edit_caption_words call, using `expect` with the current text for each edit.",
                arg("glossary").map(|g| format!(" These names/terms must be spelled exactly: {g}.")).unwrap_or_default()
            )
        }
        _ => return Err((INVALID_PARAMS, format!("Unknown prompt: {name}"))),
    };
    Ok(
        json!({ "description": name, "messages": [{ "role": "user", "content": { "type": "text", "text": text } }] }),
    )
}
