//! MCP tools: JSON-schema definitions and their implementations against the Vaakya API.
//!
//! Every result comes from a real API call; when the API cannot do something the tool says so
//! (`isError: true`) instead of pretending.

use crate::api::{enc, unwrap_doc, ApiError, VaakyaClient};
use crate::timeline as tlx;
use crate::Config;
use serde_json::{json, Map, Value};
use std::io::{Read, Seek, SeekFrom};
use std::time::{Duration, Instant};

pub struct ToolOutput {
    pub structured: Value,
    pub is_error: bool,
    /// Human summary placed before the JSON in the text content.
    pub note: Option<String>,
}

impl ToolOutput {
    fn ok(v: Value) -> Self {
        Self {
            structured: v,
            is_error: false,
            note: None,
        }
    }
    fn ok_note(note: impl Into<String>, v: Value) -> Self {
        Self {
            structured: v,
            is_error: false,
            note: Some(note.into()),
        }
    }
    pub fn error(msg: impl Into<String>) -> Self {
        let m = msg.into();
        Self {
            structured: json!({ "error": m }),
            is_error: true,
            note: Some(m),
        }
    }
    fn api(e: ApiError) -> Self {
        let mut msg = e.to_string();
        if e.upgrade {
            msg.push_str(" — this needs a higher Vaakya plan (upgrade in the app under Plans).");
        }
        Self {
            structured: json!({ "error": e.message, "status": e.status, "upgrade": e.upgrade }),
            is_error: true,
            note: Some(msg),
        }
    }

    /// MCP `CallToolResult`.
    pub fn to_result(&self) -> Value {
        let body = serde_json::to_string_pretty(&self.structured).unwrap_or_default();
        let text = match &self.note {
            Some(n) if self.is_error => n.clone(),
            Some(n) => format!("{n}\n\n{body}"),
            None => body,
        };
        json!({ "content": [{ "type": "text", "text": text }], "structuredContent": self.structured, "isError": self.is_error })
    }
}

type R = Result<ToolOutput, ToolOutput>;

impl From<ApiError> for ToolOutput {
    fn from(e: ApiError) -> Self {
        ToolOutput::api(e)
    }
}

// ---------- schema helpers ----------

fn obj(props: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
}

const PID: &str = "Vaakya project id (from list_projects).";

#[allow(clippy::too_many_arguments)]
fn tool(
    name: &str,
    title: &str,
    desc: &str,
    schema: Value,
    read_only: bool,
    destructive: bool,
    idempotent: bool,
    open_world: bool,
) -> Value {
    json!({
        "name": name, "title": title, "description": desc, "inputSchema": schema,
        "annotations": { "title": title, "readOnlyHint": read_only, "destructiveHint": destructive, "idempotentHint": idempotent, "openWorldHint": open_world }
    })
}

pub const TOOL_NAMES: &[&str] = &[
    "get_minutes",
    "list_projects",
    "get_project",
    "create_project_from_url",
    "transcribe",
    "get_captions",
    "edit_caption_words",
    "set_style",
    "list_styles",
    "search_fonts",
    "auto_trim",
    "timeline_add_clip",
    "timeline_add_music",
    "timeline_add_text",
    "timeline_split",
    "timeline_trim",
    "timeline_speed",
    "timeline_volume",
    "export",
    "get_export_status",
];

pub fn definitions() -> Vec<Value> {
    let pid = json!({ "type": ["string", "integer"], "description": PID });
    vec![
        tool("get_minutes", "Minutes and plan", "Shows the user's Vaakya plan, captioning minutes left, cloud-export minutes left and storage use.", obj(json!({}), &[]), true, false, true, false),
        tool(
            "list_projects",
            "List projects",
            "Lists the user's Vaakya projects, newest first.",
            obj(json!({
                "query": { "type": "string", "description": "Only projects whose title contains this text." },
                "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 },
                "page": { "type": "integer", "minimum": 1, "default": 1 }
            }), &[]),
            true, false, true, false,
        ),
        tool(
            "get_project",
            "Get project",
            "Shows one project: status (draft/queued/processing/done/failed), language, caption style, word count, Auto Trim cuts, timeline lanes and exports. Refreshes a running transcription's status.",
            obj(json!({ "project_id": pid }), &["project_id"]),
            false, false, true, false,
        ),
        tool(
            "create_project_from_url",
            "Create project from a media URL",
            "Downloads a DIRECT link to a video or audio file (.mp4/.mov/.webm/.mp3/.m4a/.wav…), uploads it to the user's Vaakya storage and creates a project. Page links (YouTube, Instagram, Drive viewer pages) are not supported. Optionally starts transcription (uses captioning minutes).",
            obj(json!({
                "url": { "type": "string", "format": "uri", "description": "Direct http(s) link to the media file." },
                "title": { "type": "string", "maxLength": 120 },
                "language": { "type": "string", "description": "ISO 639-1 code such as hi, ta, te, bn, en; omit to auto-detect." },
                "script": { "type": "string", "enum": ["native", "roman"], "default": "native" },
                "auto_trim": { "type": "boolean", "default": false, "description": "Also plan Auto Trim cuts (silences, fillers, retakes) when transcribing." },
                "start_transcription": { "type": "boolean", "default": false }
            }), &["url"]),
            false, false, false, true,
        ),
        tool(
            "transcribe",
            "Transcribe (generate captions)",
            "Generates word-timed captions for a project. Uses the user's captioning minutes (or their own AI key if the project is set to use it). Set wait_seconds to wait for the result; otherwise check with get_project.",
            obj(json!({
                "project_id": pid,
                "language": { "type": "string", "description": "ISO 639-1 code (hi, ta, te, kn, ml, mr, bn, gu, pa, or, ur, en…); omit to auto-detect." },
                "script": { "type": "string", "enum": ["native", "roman"], "default": "native", "description": "native = the language's own script (e.g. Devanagari); roman = Latin letters (Hinglish style)." },
                "translate_to": { "type": "string", "description": "ISO 639-1 target language for translated captions. Not available in the Vaakya API yet: setting it returns an error and starts nothing." },
                "auto_trim": { "type": "boolean", "description": "Also plan Auto Trim cuts." },
                "wait_seconds": { "type": "integer", "minimum": 0, "maximum": 300, "default": 0 }
            }), &["project_id"]),
            false, false, false, false,
        ),
        tool(
            "get_captions",
            "Get captions",
            "Returns a project's caption words with their index and timing (format json, for editing) or the caption file text (srt, vtt, ass, txt).",
            obj(json!({
                "project_id": pid,
                "format": { "type": "string", "enum": ["json", "srt", "vtt", "ass", "txt"], "default": "json" },
                "script": { "type": "string", "enum": ["native", "roman"], "default": "native", "description": "For srt/vtt/ass/txt: roman transliterates to Latin letters." },
                "offset": { "type": "integer", "minimum": 0, "default": 0, "description": "json only: first word index." },
                "limit": { "type": "integer", "minimum": 1, "maximum": 2000, "default": 500, "description": "json only: number of words." }
            }), &["project_id"]),
            true, false, true, false,
        ),
        tool(
            "edit_caption_words",
            "Edit caption words",
            "Fixes caption words: replace text/timing, delete or insert words. Edits apply in order; each index refers to the word list as it is after the previous edits. Use get_captions (json) first to see indexes.",
            obj(json!({
                "project_id": pid,
                "edits": {
                    "type": "array", "minItems": 1, "maxItems": 500,
                    "items": {
                        "type": "object",
                        "properties": {
                            "op": { "type": "string", "enum": ["replace", "delete", "insert"], "default": "replace" },
                            "index": { "type": "integer", "minimum": -1, "description": "replace/delete: the word's index. insert: insert AFTER this index (-1 = at the start)." },
                            "text": { "type": "string" },
                            "start": { "type": "number", "minimum": 0 },
                            "end": { "type": "number", "minimum": 0 },
                            "expect": { "type": "string", "description": "Optional safety check: the word's current text must equal this." }
                        },
                        "required": ["index"],
                        "additionalProperties": false
                    }
                }
            }), &["project_id", "edits"]),
            false, false, false, false,
        ),
        tool(
            "set_style",
            "Set caption style",
            "Sets the project's caption style preset (ids from list_styles), optional style overrides (JSON merge-patch over the preset, e.g. {\"colors\": …}) and font family (from search_fonts).",
            obj(json!({
                "project_id": pid,
                "preset": { "type": "string" },
                "overrides": { "type": ["object", "null"], "description": "Merge-patch over the preset spec; null clears overrides." },
                "font": { "type": "string", "description": "Font family name from search_fonts." }
            }), &["project_id"]),
            false, false, true, false,
        ),
        tool("list_styles", "List caption styles", "Searches Vaakya's caption style presets (karaoke, bold pop, minimal, regional…).", obj(json!({ "query": { "type": "string" } }), &[]), true, false, true, false),
        tool(
            "search_fonts",
            "Search fonts",
            "Searches the font library, optionally only fonts that cover a script (deva, beng, taml, telu, knda, mlym, gujr, guru, orya, arab, latn).",
            obj(json!({ "query": { "type": "string" }, "script": { "type": "string" }, "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 25 } }), &[]),
            true, false, true, false,
        ),
        tool(
            "auto_trim",
            "Auto Trim",
            "preview: lists the Auto Trim cuts planned for the project (silences, filler words, retakes) and how much time they remove. apply: turns cuts on (all, or cut_ids) and can restore cuts (restore_ids). Non-destructive. If the project has captions but no plan yet (or replan=true), the plan is made from the existing transcript first (no extra minutes).",
            obj(json!({
                "project_id": pid,
                "mode": { "type": "string", "enum": ["preview", "apply"] },
                "cut_ids": { "type": "array", "items": { "type": "integer" }, "description": "apply: only these cuts (default: all)." },
                "restore_ids": { "type": "array", "items": { "type": "integer" }, "description": "apply: turn these cuts off (keep that part)." },
                "replan": { "type": "boolean", "default": false, "description": "Make a fresh plan from the current transcript (discards earlier choices)." }
            }), &["project_id", "mode"]),
            false, false, true, false,
        ),
        tool(
            "timeline_add_clip",
            "Timeline: add video clip",
            "Adds a video clip to the project's video lane. The source is another of the user's projects (its uploaded video) or a finished upload id.",
            obj(json!({
                "project_id": pid,
                "source_project_id": { "type": ["string", "integer"] },
                "source_upload_id": { "type": ["string", "integer"] },
                "in": { "type": "number", "minimum": 0, "default": 0, "description": "Source start (s)." },
                "out": { "type": "number", "minimum": 0, "description": "Source end (s); omit for the end of the file." },
                "position": { "type": "integer", "minimum": 0, "description": "0-based position in the video lane; omit to append." },
                "speed": { "type": "number", "minimum": 0.25, "maximum": 4, "default": 1 },
                "volume": { "type": "number", "minimum": 0, "maximum": 2, "default": 1 },
                "transition": { "type": "string", "description": "Transition into this clip: fade, dissolve, wipeleft, wiperight, slideup, slidedown, circleopen, zoomin." },
                "transition_duration": { "type": "number", "default": 0.5 }
            }), &["project_id"]),
            false, false, false, false,
        ),
        tool(
            "timeline_add_music",
            "Timeline: add music",
            "Adds background music: a track from Vaakya's built-in library (track_id; call with no track to list them) or a finished audio upload. Music is ducked under speech automatically.",
            obj(json!({
                "project_id": pid,
                "track_id": { "type": "string", "description": "Library track id, e.g. chai-morning." },
                "source_upload_id": { "type": ["string", "integer"] },
                "start": { "type": "number", "minimum": 0, "default": 0 },
                "in": { "type": "number", "minimum": 0, "default": 0 },
                "out": { "type": "number", "minimum": 0 },
                "volume": { "type": "number", "minimum": 0, "maximum": 2, "default": 0.3 },
                "fade_in": { "type": "number", "minimum": 0, "default": 1 },
                "fade_out": { "type": "number", "minimum": 0, "default": 1.5 }
            }), &["project_id"]),
            false, false, false, false,
        ),
        tool(
            "timeline_add_text",
            "Timeline: add text",
            "Adds a text overlay (title, call to action) between start and end seconds.",
            obj(json!({
                "project_id": pid,
                "text": { "type": "string", "maxLength": 500 },
                "start": { "type": "number", "minimum": 0 },
                "end": { "type": "number", "minimum": 0 },
                "x": { "type": "number", "minimum": 0, "maximum": 1, "default": 0.5, "description": "Centre, fraction of width." },
                "y": { "type": "number", "minimum": 0, "maximum": 1, "default": 0.2, "description": "Centre, fraction of height." },
                "size": { "type": "number", "minimum": 0.01, "maximum": 0.3, "default": 0.05, "description": "Fraction of frame height." },
                "color": { "type": "string", "default": "#ffffff" },
                "box_color": { "type": "string" },
                "outline": { "type": "number", "minimum": 0, "maximum": 0.05 },
                "font": { "type": "string" }
            }), &["project_id", "text", "start", "end"]),
            false, false, false, false,
        ),
        tool(
            "timeline_split",
            "Timeline: split clip",
            "Splits a clip in two, `at` seconds after the clip's own start on the timeline. Clip ids come from get_project.",
            obj(json!({ "project_id": pid, "clip_id": { "type": "string" }, "at": { "type": "number", "exclusiveMinimum": 0 } }), &["project_id", "clip_id", "at"]),
            false, false, false, false,
        ),
        tool(
            "timeline_trim",
            "Timeline: trim clip",
            "Sets a clip's source in/out points in seconds (video, audio, music) or start/end on the timeline (text).",
            obj(json!({
                "project_id": pid, "clip_id": { "type": "string" },
                "in": { "type": "number", "minimum": 0 }, "out": { "type": "number", "minimum": 0 },
                "start": { "type": "number", "minimum": 0 }, "end": { "type": "number", "minimum": 0 }
            }), &["project_id", "clip_id"]),
            false, false, true, false,
        ),
        tool(
            "timeline_speed",
            "Timeline: clip speed",
            "Changes a video/audio/music clip's playback speed (0.25–4; pitch is preserved).",
            obj(json!({ "project_id": pid, "clip_id": { "type": "string" }, "speed": { "type": "number", "minimum": 0.25, "maximum": 4 } }), &["project_id", "clip_id", "speed"]),
            false, false, true, false,
        ),
        tool(
            "timeline_volume",
            "Timeline: volume",
            "Sets one clip's volume (0–2) or mutes/unmutes a whole lane (video, audio, music).",
            obj(json!({
                "project_id": pid, "clip_id": { "type": "string" },
                "volume": { "type": "number", "minimum": 0, "maximum": 2 },
                "lane": { "type": "string", "enum": ["video", "audio", "music"] },
                "muted": { "type": "boolean" }
            }), &["project_id"]),
            false, false, true, false,
        ),
        tool(
            "export",
            "Export video",
            "Starts a cloud export (render) of the project's timeline with burned-in captions. Cloud export is limited to 1080p 30 fps and to the formats in the user's plan; higher settings are clamped (see get_export_status report). Uses cloud-export minutes.",
            obj(json!({
                "project_id": pid,
                "format": { "type": "string", "enum": ["mp4", "mp4_h265", "mov", "mov_prores", "webm", "m4a", "mp3", "wav"], "default": "mp4" },
                "resolution": { "type": "integer", "enum": [720, 1080, 1440, 2160], "default": 1080, "description": "Short side in pixels." },
                "fps": { "type": "integer", "enum": [24, 25, 30, 50, 60], "default": 30 },
                "quality": { "type": "string", "enum": ["draft", "standard", "high", "max"], "default": "standard" },
                "idempotency_key": { "type": "string", "maxLength": 80, "description": "Reuse to avoid a duplicate export when retrying." }
            }), &["project_id"]),
            false, false, false, false,
        ),
        tool(
            "get_export_status",
            "Export status",
            "Checks an export started with `export`: queued / running / done / failed, the final resolution and fps, and the download address when done.",
            obj(json!({ "project_id": pid, "export_id": { "type": "string" } }), &["project_id", "export_id"]),
            true, false, true, false,
        ),
    ]
}

// ---------- argument helpers ----------

fn a<'a>(args: &'a Value, k: &str) -> Option<&'a Value> {
    args.get(k).filter(|v| !v.is_null())
}

fn id_of(v: &Value, what: &str) -> Result<String, ToolOutput> {
    let s = match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => {
            return Err(ToolOutput::error(format!(
                "{what} must be a string or number"
            )))
        }
    };
    if s.is_empty()
        || s.len() > 64
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(ToolOutput::error(format!("{what} '{s}' is not a valid id")));
    }
    Ok(s)
}

fn req_id(args: &Value, k: &str) -> Result<String, ToolOutput> {
    id_of(
        a(args, k).ok_or_else(|| ToolOutput::error(format!("{k} is required")))?,
        k,
    )
}

fn opt_str(args: &Value, k: &str) -> Result<Option<String>, ToolOutput> {
    match a(args, k) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(ToolOutput::error(format!("{k} must be a string"))),
    }
}

fn opt_f64(args: &Value, k: &str) -> Result<Option<f64>, ToolOutput> {
    match a(args, k) {
        None => Ok(None),
        Some(v) => v
            .as_f64()
            .filter(|f| f.is_finite())
            .map(Some)
            .ok_or_else(|| ToolOutput::error(format!("{k} must be a number"))),
    }
}

fn opt_u64(args: &Value, k: &str) -> Result<Option<u64>, ToolOutput> {
    match a(args, k) {
        None => Ok(None),
        Some(v) => v
            .as_u64()
            .map(Some)
            .ok_or_else(|| ToolOutput::error(format!("{k} must be a whole number ≥ 0"))),
    }
}

fn opt_bool(args: &Value, k: &str) -> Result<Option<bool>, ToolOutput> {
    match a(args, k) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(ToolOutput::error(format!("{k} must be true or false"))),
    }
}

fn lang_ok(l: &str) -> bool {
    (2..=3).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_lowercase())
}

// ---------- shared API helpers ----------

fn get_project_doc(c: &VaakyaClient, id: &str, depth: u8) -> Result<Value, ToolOutput> {
    c.get(&format!("projects/{id}?depth={depth}")).map_err(|e| {
        if e.status == 404 {
            ToolOutput::error(format!(
                "Project {id} not found (or it belongs to another account)."
            ))
        } else {
            e.into()
        }
    })
}

fn patch_project(c: &VaakyaClient, id: &str, data: Value) -> Result<Value, ToolOutput> {
    Ok(unwrap_doc(
        c.patch(&format!("projects/{id}?depth=0"), &data)?,
    ))
}

fn words_of(p: &Value) -> Vec<Value> {
    let w = p.get("words").and_then(Value::as_array).or_else(|| {
        p.get("transcript")
            .and_then(|t| t.get("words"))
            .and_then(Value::as_array)
    });
    w.cloned().unwrap_or_default()
}

fn trim_summary(plan: &Value) -> Value {
    let cuts = plan
        .get("cuts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let active: f64 = cuts
        .iter()
        .filter(|c| c.get("active").and_then(Value::as_bool).unwrap_or(false))
        .map(|c| {
            c.get("end").and_then(Value::as_f64).unwrap_or(0.0)
                - c.get("start").and_then(Value::as_f64).unwrap_or(0.0)
        })
        .sum();
    let list: Vec<Value> = cuts
        .iter()
        .map(|c| json!({ "id": c["id"], "start": c["start"], "end": c["end"], "reason": c["reason"], "detail": c.get("detail").cloned().unwrap_or(Value::Null), "confidence": c.get("confidence").cloned().unwrap_or(Value::Null), "active": c.get("active").cloned().unwrap_or(json!(false)) }))
        .collect();
    json!({
        "duration": plan.get("duration").cloned().unwrap_or(Value::Null),
        "cut_count": cuts.len(),
        "active_count": cuts.iter().filter(|c| c.get("active").and_then(Value::as_bool).unwrap_or(false)).count(),
        "seconds_removed": (active * 1000.0).round() / 1000.0,
        "cuts": list
    })
}

fn project_view(p: &Value) -> Value {
    let words = words_of(p);
    let renders: Vec<Value> = p
        .get("renders")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|r| json!({ "export_id": r.get("id"), "status": r.get("status"), "settings": r.get("export"), "created_at": r.get("createdAt") }))
        .collect();
    json!({
        "id": p.get("id"),
        "title": p.get("title"),
        "status": p.get("status"),
        "error": p.get("error"),
        "language": p.get("language"),
        "script": p.get("script"),
        "auto_trim": p.get("autoTrim"),
        "use_own_ai_key": p.get("useOwnKey"),
        "aspect": p.get("aspect"),
        "style_preset": p.get("stylePreset"),
        "style_overrides": p.get("styleOverrides"),
        "font": p.get("font"),
        "duration_sec": p.get("durationSec"),
        "word_count": words.len(),
        "has_media": tlx::project_media_path(p).is_some() || p.get("audioUpload").map(|v| !v.is_null()).unwrap_or(false),
        "auto_trim_plan": p.get("trimPlan").filter(|t| !t.is_null()).map(trim_summary),
        "timeline": tlx::summary(&tlx::timeline_of(p)),
        "timeline_customised": p.get("timeline").map(|t| !t.is_null()).unwrap_or(false),
        "exports": renders,
        "updated_at": p.get("updatedAt"),
    })
}

/// Pulls the engine job state into the project when a transcription is running.
fn sync_if_running(c: &VaakyaClient, id: &str, p: &Value) -> Option<Value> {
    let st = p.get("status").and_then(Value::as_str).unwrap_or("");
    if st == "queued" || st == "processing" {
        // read-only keys cannot POST: the status shown is then the last one Payload stored
        return c
            .post(&format!("engine/projects/{id}/sync"), &json!({}))
            .ok();
    }
    None
}

// ---------- dispatcher ----------

/// Runs one tool. `None` = no such tool (a protocol error for the caller).
pub fn call(c: &VaakyaClient, cfg: &Config, name: &str, args: &Value) -> Option<ToolOutput> {
    let empty = json!({});
    let args = if args.is_object() { args } else { &empty };
    let r: R = match name {
        "get_minutes" => get_minutes(c),
        "list_projects" => list_projects(c, args),
        "get_project" => get_project(c, args),
        "create_project_from_url" => create_project_from_url(c, cfg, args),
        "transcribe" => transcribe(c, cfg, args),
        "get_captions" => get_captions(c, args),
        "edit_caption_words" => edit_caption_words(c, args),
        "set_style" => set_style(c, args),
        "list_styles" => list_styles(c, args),
        "search_fonts" => search_fonts(c, args),
        "auto_trim" => auto_trim(c, args),
        "timeline_add_clip" => timeline_add_clip(c, args),
        "timeline_add_music" => timeline_add_music(c, args),
        "timeline_add_text" => timeline_add_text(c, args),
        "timeline_split" => timeline_edit(c, args, "split"),
        "timeline_trim" => timeline_edit(c, args, "trim"),
        "timeline_speed" => timeline_edit(c, args, "speed"),
        "timeline_volume" => timeline_edit(c, args, "volume"),
        "export" => export(c, args),
        "get_export_status" => get_export_status(c, args),
        _ => return None,
    };
    Some(r.unwrap_or_else(|e| e))
}

fn get_minutes(c: &VaakyaClient) -> R {
    let s = c.get("me/summary")?;
    let mins = |v: &Value| {
        v.get("seconds")
            .and_then(Value::as_f64)
            .map(|s| (s / 60.0 * 10.0).floor() / 10.0)
    };
    let note = format!(
        "Plan: {}. Captioning minutes left: {}. Cloud-export minutes left: {}.",
        s.get("plan").and_then(Value::as_str).unwrap_or("unknown"),
        s.get("minutes")
            .and_then(mins)
            .map(|m| m.to_string())
            .unwrap_or_else(|| "unknown".into()),
        s.get("cloudExport")
            .and_then(mins)
            .map(|m| m.to_string())
            .unwrap_or_else(|| "unknown".into()),
    );
    Ok(ToolOutput::ok_note(
        note,
        json!({ "plan": s.get("plan"), "minutes": s.get("minutes"), "cloud_export": s.get("cloudExport"), "storage": s.get("storage") }),
    ))
}

fn list_projects(c: &VaakyaClient, args: &Value) -> R {
    let limit = opt_u64(args, "limit")?.unwrap_or(20).clamp(1, 100);
    let page = opt_u64(args, "page")?.unwrap_or(1).max(1);
    let mut path = format!("projects?depth=0&limit={limit}&page={page}&sort=-updatedAt");
    if let Some(q) = opt_str(args, "query")?.filter(|q| !q.trim().is_empty()) {
        path.push_str(&format!("&where%5Btitle%5D%5Blike%5D={}", enc(q.trim())));
    }
    let r = c.get(&path)?;
    let docs: Vec<Value> = r
        .get("docs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| json!({ "id": p["id"], "title": p["title"], "status": p["status"], "language": p.get("language"), "duration_sec": p.get("durationSec"), "updated_at": p.get("updatedAt") }))
        .collect();
    Ok(ToolOutput::ok(
        json!({ "projects": docs, "total": r.get("totalDocs"), "page": r.get("page"), "total_pages": r.get("totalPages"), "has_next_page": r.get("hasNextPage") }),
    ))
}

fn get_project(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let mut p = get_project_doc(c, &id, 1)?;
    if sync_if_running(c, &id, &p).is_some() {
        p = get_project_doc(c, &id, 1)?;
    }
    Ok(ToolOutput::ok(project_view(&p)))
}

fn upload_file(c: &VaakyaClient, d: &mut crate::fetch::Downloaded) -> Result<Value, ToolOutput> {
    let up = c.post(
        "media-uploads",
        &json!({ "filename": d.filename, "size": d.size, "mime": d.mime }),
    )?;
    let uid = id_of(
        up.get("id")
            .ok_or_else(|| ToolOutput::error("Upload was not created"))?,
        "upload id",
    )?;
    let part_size = up
        .get("partSize")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(|| ToolOutput::error("Upload has no part size"))?;
    let total = up.get("totalParts").and_then(Value::as_u64).unwrap_or(1);
    let direct = up.get("direct").and_then(Value::as_bool).unwrap_or(false);
    let f = d.file.as_file_mut();
    let mut buf = vec![0u8; part_size as usize];
    let mut n = 1u64;
    while n <= total {
        let urls: Vec<Value> = if direct {
            let batch: Vec<String> = (n..=total.min(n + 99)).map(|i| i.to_string()).collect();
            c.get(&format!(
                "media-uploads/{uid}/part-urls?parts={}",
                batch.join(",")
            ))?
            .get("urls")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        } else {
            vec![]
        };
        let end = if direct { total.min(n + 99) } else { n };
        for i in n..=end {
            let len = (if i < total {
                part_size
            } else {
                d.size - part_size * (total - 1)
            }) as usize;
            f.seek(SeekFrom::Start(part_size * (i - 1)))
                .map_err(|e| ToolOutput::error(e.to_string()))?;
            f.read_exact(&mut buf[..len])
                .map_err(|e| ToolOutput::error(e.to_string()))?;
            if direct {
                let url = urls
                    .iter()
                    .find(|u| u.get("n").and_then(Value::as_u64) == Some(i))
                    .and_then(|u| u.get("url").and_then(Value::as_str))
                    .ok_or_else(|| ToolOutput::error(format!("No upload address for part {i}")))?;
                c.put_presigned(url, &buf[..len])?;
            } else {
                c.put_bytes(&format!("media-uploads/{uid}/parts/{i}"), &buf[..len])?;
            }
        }
        n = end + 1;
    }
    let done = c.post(&format!("media-uploads/{uid}/complete"), &json!({}))?;
    if let Some(err) = done
        .get("error")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        return Err(ToolOutput::error(format!(
            "Vaakya could not use this file: {err}"
        )));
    }
    Ok(done)
}

fn create_project_from_url(c: &VaakyaClient, cfg: &Config, args: &Value) -> R {
    let url = opt_str(args, "url")?.ok_or_else(|| ToolOutput::error("url is required"))?;
    let language = opt_str(args, "language")?
        .map(|l| l.trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty());
    if let Some(l) = &language {
        if !lang_ok(l) {
            return Err(ToolOutput::error(
                "language must be an ISO 639-1 code such as hi or ta",
            ));
        }
    }
    let script = opt_str(args, "script")?.unwrap_or_else(|| "native".into());
    if !["native", "roman"].contains(&script.as_str()) {
        return Err(ToolOutput::error("script must be native or roman"));
    }
    let auto_trim = opt_bool(args, "auto_trim")?.unwrap_or(false);
    let start = opt_bool(args, "start_transcription")?.unwrap_or(false);
    let mut d = crate::fetch::download(
        url.trim(),
        cfg.allow_private_urls,
        cfg.max_download_bytes,
        cfg.download_timeout,
    )
    .map_err(ToolOutput::error)?;
    let upload = upload_file(c, &mut d)?;
    let title = opt_str(args, "title")?
        .map(|t| t.trim().chars().take(120).collect::<String>())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| {
            d.filename
                .rsplit_once('.')
                .map(|(b, _)| b.to_string())
                .unwrap_or(d.filename.clone())
        });
    let mut data =
        json!({ "title": title, "upload": upload["id"], "script": script, "autoTrim": auto_trim });
    if let Some(l) = &language {
        data["language"] = json!(l);
    }
    let p = unwrap_doc(c.post("projects?depth=0", &data)?);
    let pid = id_of(
        p.get("id")
            .ok_or_else(|| ToolOutput::error("Project was not created"))?,
        "project id",
    )?;
    let mut out = json!({ "project_id": pid, "title": p["title"], "upload_id": upload["id"], "bytes": d.size, "media": upload.get("probe"), "transcription": Value::Null });
    let mut note = format!(
        "Created project {pid} (\"{}\") from {} MB of media.",
        p["title"].as_str().unwrap_or(""),
        (d.size as f64 / 1048576.0 * 10.0).round() / 10.0
    );
    if start {
        match c.post(&format!("engine/projects/{pid}/transcribe"), &json!({})) {
            Ok(j) => {
                out["transcription"] = json!({ "started": true, "job_id": j.get("jobId") });
                note.push_str(" Transcription started; check with get_project.");
            }
            Err(e) => {
                out["transcription"] =
                    json!({ "started": false, "error": e.message, "upgrade": e.upgrade });
                note.push_str(&format!(" Transcription did not start: {}", e.message));
            }
        }
    }
    Ok(ToolOutput::ok_note(note, out))
}

fn transcribe(c: &VaakyaClient, cfg: &Config, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    if let Some(t) = opt_str(args, "translate_to")?.filter(|t| !t.trim().is_empty()) {
        return Err(ToolOutput::error(format!(
            "Translation (translate_to={t}) is not available in the Vaakya API yet, so nothing was started and no minutes were used. Transcribe without translate_to, or use script=roman for Latin-letter captions."
        )));
    }
    let mut patch = Map::new();
    if let Some(l) = opt_str(args, "language")? {
        let l = l.trim().to_ascii_lowercase();
        if !l.is_empty() && !lang_ok(&l) {
            return Err(ToolOutput::error(
                "language must be an ISO 639-1 code such as hi or ta",
            ));
        }
        patch.insert(
            "language".into(),
            if l.is_empty() { Value::Null } else { json!(l) },
        );
    }
    if let Some(s) = opt_str(args, "script")? {
        if !["native", "roman"].contains(&s.as_str()) {
            return Err(ToolOutput::error("script must be native or roman"));
        }
        patch.insert("script".into(), json!(s));
    }
    if let Some(t) = opt_bool(args, "auto_trim")? {
        patch.insert("autoTrim".into(), json!(t));
    }
    let wait = opt_u64(args, "wait_seconds")?.unwrap_or(0).min(300);
    get_project_doc(c, &id, 0)?; // clear 404 before anything changes
    if !patch.is_empty() {
        patch_project(c, &id, Value::Object(patch))?;
    }
    let j = c.post(&format!("engine/projects/{id}/transcribe"), &json!({}))?;
    let job = j.get("jobId").cloned().unwrap_or(Value::Null);
    let deadline = Instant::now() + Duration::from_secs(wait);
    let mut status = json!({ "status": "queued", "error": null });
    if wait > 0 {
        loop {
            status = c.post(&format!("engine/projects/{id}/sync"), &json!({}))?;
            let s = status.get("status").and_then(Value::as_str).unwrap_or("");
            if s == "done" || s == "failed" || Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(
                cfg.poll_interval
                    .min(deadline.saturating_duration_since(Instant::now())),
            );
        }
    }
    let st = status
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("queued")
        .to_string();
    let mut out =
        json!({ "project_id": id, "job_id": job, "status": st, "error": status.get("error") });
    if st == "done" {
        let p = get_project_doc(c, &id, 0)?;
        out["word_count"] = json!(words_of(&p).len());
        out["duration_sec"] = p.get("durationSec").cloned().unwrap_or(Value::Null);
        out["language"] = p.get("language").cloned().unwrap_or(Value::Null);
    }
    let note = match st.as_str() {
        "done" => "Captions are ready. Use get_captions to read or edit them.".to_string(),
        "failed" => format!(
            "Transcription failed: {}",
            status
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown error")
        ),
        _ => "Transcription is running; check with get_project.".to_string(),
    };
    if st == "failed" {
        return Ok(ToolOutput {
            structured: out,
            is_error: true,
            note: Some(note),
        });
    }
    Ok(ToolOutput::ok_note(note, out))
}

fn get_captions(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let format = opt_str(args, "format")?
        .unwrap_or_else(|| "json".into())
        .to_ascii_lowercase();
    let script = opt_str(args, "script")?.unwrap_or_else(|| "native".into());
    if !["native", "roman"].contains(&script.as_str()) {
        return Err(ToolOutput::error("script must be native or roman"));
    }
    match format.as_str() {
        "json" => {
            let p = get_project_doc(c, &id, 0)?;
            let words = words_of(&p);
            if words.is_empty() {
                return Err(ToolOutput::error(
                    "This project has no captions yet. Run transcribe first.",
                ));
            }
            let offset = opt_u64(args, "offset")?.unwrap_or(0) as usize;
            let limit = opt_u64(args, "limit")?.unwrap_or(500).clamp(1, 2000) as usize;
            let slice: Vec<Value> = words
                .iter()
                .enumerate()
                .skip(offset)
                .take(limit)
                .map(|(i, w)| json!({ "index": i, "text": w.get("text"), "start": w.get("start"), "end": w.get("end") }))
                .collect();
            Ok(ToolOutput::ok(
                json!({ "project_id": id, "language": p.get("language"), "total_words": words.len(), "offset": offset, "words": slice, "next_offset": if offset + limit < words.len() { json!(offset + limit) } else { Value::Null } }),
            ))
        }
        "srt" | "vtt" | "ass" | "txt" => {
            let text = c.post_text(
                &format!("engine/projects/{id}/export-captions"),
                &json!({ "format": format, "script": script }),
            )?;
            Ok(ToolOutput {
                structured: json!({ "project_id": id, "format": format, "script": script, "content": text }),
                is_error: false,
                note: None,
            })
        }
        _ => Err(ToolOutput::error(
            "format must be json, srt, vtt, ass or txt",
        )),
    }
}

fn edit_caption_words(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let edits = a(args, "edits")
        .and_then(Value::as_array)
        .filter(|e| !e.is_empty())
        .ok_or_else(|| ToolOutput::error("edits must be a non-empty list"))?;
    if edits.len() > 500 {
        return Err(ToolOutput::error("At most 500 edits per call."));
    }
    let p = get_project_doc(c, &id, 0)?;
    let mut words = words_of(&p);
    if words.is_empty() {
        return Err(ToolOutput::error(
            "This project has no captions yet. Run transcribe first.",
        ));
    }
    let mut changed = vec![];
    for (n, e) in edits.iter().enumerate() {
        let op = e.get("op").and_then(Value::as_str).unwrap_or("replace");
        let idx = e
            .get("index")
            .and_then(Value::as_i64)
            .ok_or_else(|| ToolOutput::error(format!("edit {n}: index is required")))?;
        let bad = |m: String| {
            ToolOutput::error(format!(
                "edit {n} ({op} at {idx}): {m}. No changes were saved."
            ))
        };
        let text = e.get("text").and_then(Value::as_str).map(str::trim);
        let start = e.get("start").and_then(Value::as_f64);
        let end = e.get("end").and_then(Value::as_f64);
        if op != "insert" {
            if idx < 0 || idx as usize >= words.len() {
                return Err(bad(format!("index out of range (0–{})", words.len() - 1)));
            }
            if let Some(x) = e.get("expect").and_then(Value::as_str) {
                let cur = words[idx as usize]
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if cur != x {
                    return Err(bad(format!("expected '{x}' but the word is '{cur}'")));
                }
            }
        }
        match op {
            "replace" => {
                let w = &mut words[idx as usize];
                if let Some(t) = text {
                    if t.is_empty() {
                        return Err(bad("text is empty (use op delete to remove a word)".into()));
                    }
                    w["text"] = json!(t);
                }
                let s = start.unwrap_or_else(|| w["start"].as_f64().unwrap_or(0.0));
                let en = end.unwrap_or_else(|| w["end"].as_f64().unwrap_or(0.0));
                if !(s.is_finite() && en.is_finite() && s >= 0.0 && en > s) {
                    return Err(bad(format!(
                        "timing {s}–{en} is not valid (end must be after start)"
                    )));
                }
                w["start"] = json!(s);
                w["end"] = json!(en);
                changed.push(json!({ "op": "replace", "index": idx, "word": w.clone() }));
            }
            "delete" => {
                let w = words.remove(idx as usize);
                changed.push(json!({ "op": "delete", "index": idx, "removed": w.get("text") }));
            }
            "insert" => {
                if idx < -1 || idx >= words.len() as i64 {
                    return Err(bad(format!(
                        "insert position out of range (-1–{})",
                        words.len() - 1
                    )));
                }
                let t = text
                    .filter(|t| !t.is_empty())
                    .ok_or_else(|| bad("text is required".into()))?;
                let (s, en) = (
                    start.ok_or_else(|| bad("start is required".into()))?,
                    end.ok_or_else(|| bad("end is required".into()))?,
                );
                if !(s >= 0.0 && en > s) {
                    return Err(bad("end must be after start".into()));
                }
                let at = (idx + 1) as usize;
                words.insert(at, json!({ "text": t, "start": s, "end": en, "prob": 1.0 }));
                changed.push(json!({ "op": "insert", "index": at, "word": words[at].clone() }));
            }
            _ => return Err(bad("op must be replace, delete or insert".into())),
        }
    }
    patch_project(c, &id, json!({ "words": words }))?;
    Ok(ToolOutput::ok_note(
        format!("Saved {} caption edit(s).", changed.len()),
        json!({ "project_id": id, "total_words": words.len(), "changes": changed }),
    ))
}

fn set_style(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let mut data = Map::new();
    if let Some(preset) = opt_str(args, "preset")? {
        let preset = preset.trim().to_string();
        let r = c.get(&format!("engine/styles?q={}", enc(&preset)))?;
        let found = r
            .get("styles")
            .and_then(Value::as_array)
            .map(|s| {
                s.iter()
                    .any(|x| x.get("id").and_then(Value::as_str) == Some(preset.as_str()))
            })
            .unwrap_or(false);
        if !found {
            return Err(ToolOutput::error(format!(
                "No caption style with id '{preset}'. Use list_styles to find one."
            )));
        }
        data.insert("stylePreset".into(), json!(preset));
    }
    if let Some(o) = args.get("overrides") {
        if !(o.is_object() || o.is_null()) {
            return Err(ToolOutput::error(
                "overrides must be an object (or null to clear)",
            ));
        }
        data.insert("styleOverrides".into(), o.clone());
    }
    if let Some(font) = opt_str(args, "font")? {
        let font = font.trim().to_string();
        let r = c.get(&format!("engine/fonts?q={}", enc(&font)))?;
        let fam = r.get("fonts").and_then(Value::as_array).and_then(|f| {
            f.iter().find(|x| {
                x.get("family")
                    .and_then(Value::as_str)
                    .map(|s| s.eq_ignore_ascii_case(&font))
                    .unwrap_or(false)
                    || x.get("id").and_then(Value::as_str) == Some(font.as_str())
            })
        });
        let Some(fam) = fam else {
            return Err(ToolOutput::error(format!(
                "No font named '{font}'. Use search_fonts to find one."
            )));
        };
        data.insert(
            "font".into(),
            fam.get("family").cloned().unwrap_or(json!(font)),
        );
    }
    if data.is_empty() {
        return Err(ToolOutput::error("Give a preset, overrides and/or font."));
    }
    let p = patch_project(c, &id, Value::Object(data))?;
    Ok(ToolOutput::ok_note(
        "Caption style saved.",
        json!({ "project_id": id, "style_preset": p.get("stylePreset"), "style_overrides": p.get("styleOverrides"), "font": p.get("font") }),
    ))
}

fn list_styles(c: &VaakyaClient, args: &Value) -> R {
    let q = opt_str(args, "query")?.unwrap_or_default();
    let r = c.get(&format!("engine/styles?q={}", enc(q.trim())))?;
    let styles: Vec<Value> = r
        .get("styles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| json!({ "id": s["id"], "name": s["name"], "group": s.get("group_label").or(s.get("group")), "description": s.get("description"), "tags": s.get("tags"), "font": s.get("font") }))
        .collect();
    Ok(ToolOutput::ok(
        json!({ "count": styles.len(), "styles": styles }),
    ))
}

fn search_fonts(c: &VaakyaClient, args: &Value) -> R {
    let q = opt_str(args, "query")?.unwrap_or_default();
    let mut path = format!("engine/fonts?q={}", enc(q.trim()));
    if let Some(s) = opt_str(args, "script")?.filter(|s| !s.trim().is_empty()) {
        path.push_str(&format!("&script={}", enc(s.trim())));
    }
    let limit = opt_u64(args, "limit")?.unwrap_or(25).clamp(1, 100) as usize;
    let r = c.get(&path)?;
    let fonts: Vec<Value> = r
        .get("fonts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(limit)
        .map(|f| json!({ "family": f["family"], "id": f.get("id"), "category": f.get("category"), "scripts": f.get("scripts"), "variable": f.get("variable"), "weights": f.get("weights"), "licence": f.get("licence") }))
        .collect();
    Ok(ToolOutput::ok(
        json!({ "count": r.get("count"), "shown": fonts.len(), "fonts": fonts }),
    ))
}

fn id_list(args: &Value, k: &str) -> Result<Vec<i64>, ToolOutput> {
    match a(args, k) {
        None => Ok(vec![]),
        Some(Value::Array(v)) => v
            .iter()
            .map(|x| {
                x.as_i64()
                    .ok_or_else(|| ToolOutput::error(format!("{k} must be a list of cut ids")))
            })
            .collect(),
        Some(_) => Err(ToolOutput::error(format!("{k} must be a list of cut ids"))),
    }
}

fn auto_trim(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let mode = opt_str(args, "mode")?.unwrap_or_default();
    if mode != "preview" && mode != "apply" {
        return Err(ToolOutput::error("mode must be preview or apply"));
    }
    let replan = opt_bool(args, "replan")?.unwrap_or(false);
    let p = get_project_doc(c, &id, 0)?;
    let existing = p
        .get("trimPlan")
        .filter(|t| !t.is_null() && !replan)
        .cloned();
    let plan = match existing {
        Some(plan) => plan,
        None => {
            if words_of(&p).is_empty() {
                return Err(ToolOutput::error(
                    "This project has no captions yet; Auto Trim reads the words. Run transcribe first.",
                ));
            }
            let r = c.post(&format!("engine/projects/{id}/trim-plan"), &json!({}))?;
            r.get("trimPlan")
                .filter(|t| !t.is_null())
                .cloned()
                .ok_or_else(|| ToolOutput::error("Vaakya did not return an Auto Trim plan."))?
        }
    };
    if mode == "preview" {
        return Ok(ToolOutput::ok(
            json!({ "project_id": id, "plan": trim_summary(&plan) }),
        ));
    }
    let cuts = plan
        .get("cuts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let known: Vec<i64> = cuts
        .iter()
        .filter_map(|c| c.get("id").and_then(Value::as_i64))
        .collect();
    let mut on = id_list(args, "cut_ids")?;
    let off = id_list(args, "restore_ids")?;
    if on.is_empty() && off.is_empty() {
        on = known.clone();
    }
    for x in on.iter().chain(off.iter()) {
        if !known.contains(x) {
            return Err(ToolOutput::error(format!(
                "Cut {x} is not in this project's plan (cuts: {known:?})."
            )));
        }
    }
    if on.iter().any(|x| off.contains(x)) {
        return Err(ToolOutput::error(
            "A cut cannot be in both cut_ids and restore_ids.",
        ));
    }
    let mut cur = plan;
    let mut toggled = 0;
    for (want, ids) in [(true, &on), (false, &off)] {
        for cid in ids {
            let active = cur
                .get("cuts")
                .and_then(Value::as_array)
                .and_then(|cs| {
                    cs.iter()
                        .find(|c| c.get("id").and_then(Value::as_i64) == Some(*cid))
                })
                .and_then(|c| c.get("active").and_then(Value::as_bool))
                .unwrap_or(false);
            if active != want {
                let r = c.post(
                    &format!("engine/projects/{id}/trim-toggle"),
                    &json!({ "cutId": cid, "active": want }),
                )?;
                cur = r.get("trimPlan").cloned().unwrap_or(cur);
                toggled += 1;
            }
        }
    }
    let sum = trim_summary(&cur);
    Ok(ToolOutput::ok_note(
        format!(
            "Auto Trim updated ({toggled} change(s)); {} of {} cuts on, {}s removed.",
            sum["active_count"], sum["cut_count"], sum["seconds_removed"]
        ),
        json!({ "project_id": id, "plan": sum }),
    ))
}

/// Load → edit → save the timeline. Returns the saved summary.
fn with_timeline<F>(c: &VaakyaClient, id: &str, f: F) -> Result<(Value, String), ToolOutput>
where
    F: FnOnce(&mut Value, &Value) -> Result<String, ToolOutput>,
{
    let p = get_project_doc(c, id, 1)?;
    let mut tl = tlx::timeline_of(&p);
    let msg = f(&mut tl, &p)?;
    let saved = patch_project(c, id, json!({ "timeline": tl }))?;
    let view = tlx::summary(
        saved
            .get("timeline")
            .filter(|t| t.get("tracks").is_some())
            .unwrap_or(&tl),
    );
    Ok((view, msg))
}

fn upload_engine_path(c: &VaakyaClient, upload_id: &str) -> Result<String, ToolOutput> {
    let u = c.get(&format!("media-uploads/{upload_id}"))?;
    if u.get("status").and_then(Value::as_str) != Some("complete") {
        return Err(ToolOutput::error(format!(
            "Upload {upload_id} is not finished (status {}).",
            u.get("status").and_then(Value::as_str).unwrap_or("unknown")
        )));
    }
    u.get("enginePath")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| ToolOutput::error(format!("Upload {upload_id} has no usable media.")))
}

fn timeline_add_clip(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let src = match (a(args, "source_project_id"), a(args, "source_upload_id")) {
        (Some(sp), None) => {
            let sid = id_of(sp, "source_project_id")?;
            let sp = get_project_doc(c, &sid, 1)?;
            tlx::project_media_path(&sp)
                .ok_or_else(|| ToolOutput::error(format!("Project {sid} has no uploaded video.")))?
        }
        (None, Some(u)) => upload_engine_path(c, &id_of(u, "source_upload_id")?)?,
        _ => {
            return Err(ToolOutput::error(
                "Give exactly one of source_project_id or source_upload_id.",
            ))
        }
    };
    let clip = tlx::VideoClip {
        src,
        src_in: opt_f64(args, "in")?.unwrap_or(0.0),
        out: opt_f64(args, "out")?,
        speed: opt_f64(args, "speed")?.unwrap_or(1.0),
        volume: opt_f64(args, "volume")?.unwrap_or(1.0),
        position: opt_u64(args, "position")?.map(|p| p as usize),
        transition: opt_str(args, "transition")?.map(|k| (k, 0.0)),
    };
    let td = opt_f64(args, "transition_duration")?.unwrap_or(0.5);
    let clip = tlx::VideoClip {
        transition: clip.transition.map(|(k, _)| (k, td)),
        ..clip
    };
    if let Some((k, _)) = &clip.transition {
        const XF: &[&str] = &[
            "fade",
            "dissolve",
            "wipeleft",
            "wiperight",
            "wipeup",
            "wipedown",
            "slideleft",
            "slideright",
            "slideup",
            "slidedown",
            "circleopen",
            "circleclose",
            "zoomin",
            "fadeblack",
            "fadewhite",
        ];
        if !XF.contains(&k.as_str()) {
            return Err(ToolOutput::error(format!(
                "Unknown transition '{k}'. Use one of: {}",
                XF.join(", ")
            )));
        }
    }
    let (view, cid) = with_timeline(c, &id, |tl, _| {
        tlx::add_video_clip(tl, clip).map_err(ToolOutput::error)
    })?;
    Ok(ToolOutput::ok_note(
        format!("Added video clip {cid}."),
        json!({ "project_id": id, "clip_id": cid, "timeline": view }),
    ))
}

fn timeline_add_music(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let src = match (opt_str(args, "track_id")?, a(args, "source_upload_id")) {
        (Some(t), None) => {
            let lib = c.get("library/music")?;
            let tracks = lib
                .get("tracks")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            match tracks
                .iter()
                .find(|x| x.get("id").and_then(Value::as_str) == Some(t.trim()))
            {
                Some(x) => x
                    .get("enginePath")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| ToolOutput::error("Library track has no file"))?,
                None => {
                    let list: Vec<Value> = tracks.iter().map(|x| json!({ "id": x["id"], "title": x["title"], "mood": x["mood"], "bpm": x["bpm"], "duration": x["duration"] })).collect();
                    return Err(ToolOutput {
                        structured: json!({ "error": format!("No library track '{t}'"), "tracks": list }),
                        is_error: true,
                        note: Some(format!(
                            "No library track '{t}'. Available: {}",
                            tracks
                                .iter()
                                .filter_map(|x| x["id"].as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )),
                    });
                }
            }
        }
        (None, Some(u)) => upload_engine_path(c, &id_of(u, "source_upload_id")?)?,
        (None, None) => {
            let lib = c.get("library/music")?;
            let list: Vec<Value> = lib.get("tracks").and_then(Value::as_array).into_iter().flatten().map(|x| json!({ "id": x["id"], "title": x["title"], "mood": x["mood"], "bpm": x["bpm"], "duration": x["duration"], "licence": x.get("licence") })).collect();
            return Ok(ToolOutput::ok_note(
                "No track given; here is the built-in music library. Call again with track_id.",
                json!({ "tracks": list }),
            ));
        }
        _ => {
            return Err(ToolOutput::error(
                "Give track_id or source_upload_id, not both.",
            ))
        }
    };
    let clip = tlx::AudioClip {
        src,
        start: opt_f64(args, "start")?.unwrap_or(0.0),
        src_in: opt_f64(args, "in")?.unwrap_or(0.0),
        out: opt_f64(args, "out")?,
        volume: opt_f64(args, "volume")?.unwrap_or(0.3),
        fade_in: opt_f64(args, "fade_in")?.unwrap_or(1.0),
        fade_out: opt_f64(args, "fade_out")?.unwrap_or(1.5),
    };
    let (view, cid) = with_timeline(c, &id, |tl, _| {
        tlx::add_audio_clip(tl, "music", clip).map_err(ToolOutput::error)
    })?;
    Ok(ToolOutput::ok_note(
        format!("Added music clip {cid}."),
        json!({ "project_id": id, "clip_id": cid, "timeline": view }),
    ))
}

fn timeline_add_text(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let text = opt_str(args, "text")?.ok_or_else(|| ToolOutput::error("text is required"))?;
    let start = opt_f64(args, "start")?.ok_or_else(|| ToolOutput::error("start is required"))?;
    let end = opt_f64(args, "end")?.ok_or_else(|| ToolOutput::error("end is required"))?;
    let mut style = Map::new();
    style.insert("text".into(), json!(text));
    for k in ["x", "y", "size", "outline"] {
        if let Some(v) = opt_f64(args, k)? {
            style.insert(k.into(), json!(v));
        }
    }
    for k in ["color", "box_color", "font"] {
        if let Some(v) = opt_str(args, k)? {
            style.insert(k.into(), json!(v.trim()));
        }
    }
    let (view, cid) = with_timeline(c, &id, |tl, _| {
        tlx::add_text_clip(tl, start, end, style).map_err(ToolOutput::error)
    })?;
    Ok(ToolOutput::ok_note(
        format!("Added text clip {cid}."),
        json!({ "project_id": id, "clip_id": cid, "timeline": view }),
    ))
}

fn timeline_edit(c: &VaakyaClient, args: &Value, what: &str) -> R {
    let id = req_id(args, "project_id")?;
    let clip = opt_str(args, "clip_id")?;
    let need_clip = || {
        clip.clone()
            .ok_or_else(|| ToolOutput::error("clip_id is required"))
    };
    let (view, msg) = match what {
        "split" => {
            let cid = need_clip()?;
            let at = opt_f64(args, "at")?.ok_or_else(|| ToolOutput::error("at is required"))?;
            with_timeline(c, &id, |tl, _| {
                tlx::split(tl, &cid, at)
                    .map(|(l, r)| format!("Split {l}; the second part is {r}."))
                    .map_err(ToolOutput::error)
            })?
        }
        "trim" => {
            let cid = need_clip()?;
            let (i, o, s, e) = (
                opt_f64(args, "in")?,
                opt_f64(args, "out")?,
                opt_f64(args, "start")?,
                opt_f64(args, "end")?,
            );
            with_timeline(c, &id, |tl, _| {
                let is_text = tl["tracks"].as_array().into_iter().flatten().any(|t| {
                    t["kind"] == "text"
                        && t["clips"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .any(|x| x["id"].as_str() == Some(cid.as_str()))
                });
                let (x, y) = if is_text {
                    (s.or(i), e.or(o))
                } else {
                    (i.or(s), o.or(e))
                };
                tlx::trim(tl, &cid, x, y)
                    .map(|_| format!("Trimmed {cid}."))
                    .map_err(ToolOutput::error)
            })?
        }
        "speed" => {
            let cid = need_clip()?;
            let sp =
                opt_f64(args, "speed")?.ok_or_else(|| ToolOutput::error("speed is required"))?;
            with_timeline(c, &id, |tl, _| {
                tlx::set_speed(tl, &cid, sp)
                    .map(|_| format!("{cid} now plays at {sp}x."))
                    .map_err(ToolOutput::error)
            })?
        }
        "volume" => {
            let vol = opt_f64(args, "volume")?;
            let lane = opt_str(args, "lane")?;
            let muted = opt_bool(args, "muted")?;
            match (clip.clone(), vol, lane, muted) {
                (Some(cid), Some(v), None, None) => with_timeline(c, &id, |tl, _| {
                    tlx::set_clip_volume(tl, &cid, v)
                        .map(|_| format!("{cid} volume set to {v}."))
                        .map_err(ToolOutput::error)
                })?,
                (None, None, Some(l), Some(m)) => with_timeline(c, &id, |tl, _| {
                    tlx::set_lane_muted(tl, &l, m)
                        .map(|_| format!("{l} lane {}.", if m { "muted" } else { "unmuted" }))
                        .map_err(ToolOutput::error)
                })?,
                _ => return Err(ToolOutput::error("Give clip_id + volume, or lane + muted.")),
            }
        }
        _ => unreachable!(),
    };
    Ok(ToolOutput::ok_note(
        msg,
        json!({ "project_id": id, "timeline": view }),
    ))
}

fn export(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let format = opt_str(args, "format")?.unwrap_or_else(|| "mp4".into());
    let (container, codec) = match format.as_str() {
        "mp4" | "mp4_h264" => ("mp4", "h264"),
        "mp4_h265" | "mp4_hevc" => ("mp4", "h265"),
        "mov" | "mov_h264" => ("mov", "h264"),
        "mov_prores" => ("mov", "prores"),
        "webm" | "webm_vp9" => ("webm", "vp9"),
        "m4a" => ("m4a", "h264"),
        "mp3" => ("mp3", "h264"),
        "wav" => ("wav", "h264"),
        _ => {
            return Err(ToolOutput::error(
                "format must be mp4, mp4_h265, mov, mov_prores, webm, m4a, mp3 or wav",
            ))
        }
    };
    let resolution = opt_u64(args, "resolution")?.unwrap_or(1080);
    if ![720, 1080, 1440, 2160].contains(&resolution) {
        return Err(ToolOutput::error(
            "resolution must be 720, 1080, 1440 or 2160",
        ));
    }
    let fps = opt_u64(args, "fps")?.unwrap_or(30);
    if ![24, 25, 30, 50, 60].contains(&fps) {
        return Err(ToolOutput::error("fps must be 24, 25, 30, 50 or 60"));
    }
    let quality = opt_str(args, "quality")?.unwrap_or_else(|| "standard".into());
    if !["draft", "standard", "high", "max"].contains(&quality.as_str()) {
        return Err(ToolOutput::error(
            "quality must be draft, standard, high or max",
        ));
    }
    let key = opt_str(args, "idempotency_key")?.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let body = json!({ "export": { "container": container, "codec": codec, "resolution": resolution, "fps": fps, "quality": quality }, "idempotencyKey": key });
    let r = c.post(&format!("engine/projects/{id}/render"), &body)?;
    let mut note = format!(
        "Export {} started ({format}, {resolution}p, {fps} fps). Check it with get_export_status.",
        r["id"].as_str().unwrap_or("?")
    );
    if resolution > 1080 || fps > 30 {
        note.push_str(" Cloud exports are capped at 1080p 30 fps, so this will be clamped; 4K/60 fps exports run in the Vaakya desktop app.");
    }
    Ok(ToolOutput::ok_note(
        note,
        json!({ "project_id": id, "export_id": r.get("id"), "status": r.get("status"), "requested": body["export"], "idempotency_key": key }),
    ))
}

fn get_export_status(c: &VaakyaClient, args: &Value) -> R {
    let id = req_id(args, "project_id")?;
    let rid = req_id(args, "export_id")?;
    let r = c
        .get(&format!("engine/projects/{id}/renders/{rid}"))
        .map_err(|e| {
            if e.status == 404 {
                ToolOutput::error(format!("Export {rid} not found on project {id}."))
            } else {
                e.into()
            }
        })?;
    let status = r
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    let mut out = json!({ "project_id": id, "export_id": rid, "status": status, "error": r.get("error"), "report": r.get("report") });
    let note = match status.as_str() {
        "done" => {
            let url = format!("{}/engine/projects/{id}/renders/{rid}/file", c.api_root());
            out["download_url"] = json!(url);
            out["download_note"] = json!("Download with the same API key (Authorization: Bearer …), or open the project in the Vaakya app and download it there.");
            let rep = r.get("report").cloned().unwrap_or(Value::Null);
            let clamped = rep
                .get("clamped")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("; ")
                })
                .unwrap_or_default();
            format!(
                "Export ready: {}x{} at {} fps, {}s.{}",
                rep["width"],
                rep["height"],
                rep["fps"],
                rep["duration"],
                if clamped.is_empty() {
                    String::new()
                } else {
                    format!(" Adjusted for your plan: {clamped}.")
                }
            )
        }
        "failed" => format!(
            "Export failed: {}",
            r.get("error")
                .and_then(Value::as_str)
                .unwrap_or("unknown error")
        ),
        s => format!("Export is {s}."),
    };
    if status == "failed" {
        return Ok(ToolOutput {
            structured: out,
            is_error: true,
            note: Some(note),
        });
    }
    Ok(ToolOutput::ok_note(note, out))
}
