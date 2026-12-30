//! End-to-end tests: MCP protocol + every tool against a local mock of the Vaakya API, auth
//! failures, and both transports (stdio binary, Streamable HTTP).

mod mock;

use mock::{KEY, RO_KEY};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::Arc;
use std::time::Duration;
use vaakya_mcp::api::VaakyaClient;
use vaakya_mcp::http::{router, HttpConfig};
use vaakya_mcp::protocol::{Server, Session};
use vaakya_mcp::{tools, Config};

fn cfg() -> Config {
    Config {
        allow_private_urls: true,
        max_download_bytes: 1 << 20,
        download_timeout: Duration::from_secs(20),
        poll_interval: Duration::from_millis(10),
    }
}

struct H {
    server: Server,
    session: Session,
    mock: mock::M,
    base: String,
    next: i64,
}

impl H {
    fn new_with_key(key: &str) -> Self {
        let (base, mock) = mock::start();
        let mut h = H {
            server: Server::new(cfg()),
            session: Session::new(VaakyaClient::new(&base, key)),
            mock,
            base,
            next: 1,
        };
        let r = h.rpc("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }));
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert!(h
            .server
            .handle(
                &h.session,
                &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
            )
            .is_none());
        h
    }
    fn new() -> Self {
        Self::new_with_key(KEY)
    }
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        self.server
            .handle(
                &self.session,
                &json!({ "jsonrpc": "2.0", "id": self.next, "method": method, "params": params }),
            )
            .expect("response")
    }
    /// tools/call → (structuredContent, isError, text)
    fn call(&mut self, name: &str, args: Value) -> (Value, bool, String) {
        let r = self.rpc("tools/call", json!({ "name": name, "arguments": args }));
        let res = r
            .get("result")
            .unwrap_or_else(|| panic!("tools/call {name} → {r}"));
        let text = res["content"][0]["text"].as_str().unwrap_or("").to_string();
        assert_eq!(res["content"][0]["type"], "text");
        (
            res["structuredContent"].clone(),
            res["isError"].as_bool().unwrap(),
            text,
        )
    }
    fn ok(&mut self, name: &str, args: Value) -> Value {
        let (v, e, t) = self.call(name, args);
        assert!(!e, "{name} failed: {t}");
        v
    }
    fn err(&mut self, name: &str, args: Value) -> String {
        let (_, e, t) = self.call(name, args);
        assert!(e, "{name} should fail but returned: {t}");
        t
    }
    fn project(&self, id: &str) -> Value {
        self.mock.lock().unwrap().projects[id].clone()
    }
    fn log(&self) -> Vec<String> {
        self.mock.lock().unwrap().log.clone()
    }
}

// ---------------- protocol ----------------

#[test]
fn handshake_and_lifecycle() {
    let (base, _m) = mock::start();
    let server = Server::new(cfg());
    let s = Session::new(VaakyaClient::new(&base, KEY));
    // before initialize: ping ok, tools refused
    let r = server
        .handle(&s, &json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
        .unwrap();
    assert_eq!(r["result"], json!({}));
    let r = server
        .handle(
            &s,
            &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        )
        .unwrap();
    assert_eq!(r["error"]["code"], -32600);
    // initialize
    let r = server
        .handle(&s, &json!({ "jsonrpc": "2.0", "id": "a", "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "c", "version": "0" } } }))
        .unwrap();
    assert_eq!(r["id"], "a");
    let res = &r["result"];
    assert_eq!(res["protocolVersion"], "2025-06-18");
    assert_eq!(res["serverInfo"]["name"], "vaakya-mcp");
    assert!(res["capabilities"]["tools"].is_object());
    assert!(res["capabilities"]["resources"].is_object());
    assert!(res["capabilities"]["prompts"].is_object());
    assert!(res["instructions"].as_str().unwrap().contains("transcribe"));
    assert!(server
        .handle(
            &s,
            &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
        )
        .is_none());
    // errors
    let r = server
        .handle(&s, &json!({ "jsonrpc": "2.0", "id": 3, "method": "nope" }))
        .unwrap();
    assert_eq!(r["error"]["code"], -32601);
    let r = server
        .handle(&s, &json!({ "id": 4, "method": "ping" }))
        .unwrap();
    assert_eq!(r["error"]["code"], -32600);
    let r = server.handle(&s, &json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "no_such_tool", "arguments": {} } })).unwrap();
    assert_eq!(r["error"]["code"], -32602);
    // a response from the client is accepted silently
    assert!(server
        .handle(&s, &json!({ "jsonrpc": "2.0", "id": 9, "result": {} }))
        .is_none());
}

#[test]
fn older_protocol_version_is_echoed_unknown_gets_latest() {
    let (base, _m) = mock::start();
    let server = Server::new(cfg());
    let s = Session::new(VaakyaClient::new(&base, KEY));
    let r = server.handle(&s, &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26", "capabilities": {} } })).unwrap();
    assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
    let s2 = Session::new(VaakyaClient::new(&base, KEY));
    let r = server.handle(&s2, &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "1999-01-01", "capabilities": {} } })).unwrap();
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
}

#[test]
fn tools_list_has_all_tools_with_schemas() {
    let mut h = H::new();
    let r = h.rpc("tools/list", json!({}));
    let list = r["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = list.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, tools::TOOL_NAMES);
    assert_eq!(list.len(), 20);
    for t in list {
        assert_eq!(t["inputSchema"]["type"], "object", "{}", t["name"]);
        assert!(t["inputSchema"]["properties"].is_object());
        assert!(t["description"].as_str().unwrap().len() > 20);
        for req in t["inputSchema"]["required"].as_array().unwrap() {
            assert!(
                t["inputSchema"]["properties"]
                    .get(req.as_str().unwrap())
                    .is_some(),
                "{} requires undeclared {req}",
                t["name"]
            );
        }
        assert!(t["annotations"]["readOnlyHint"].is_boolean());
    }
    let tr = list.iter().find(|t| t["name"] == "transcribe").unwrap();
    assert_eq!(
        tr["inputSchema"]["properties"]["script"]["enum"],
        json!(["native", "roman"])
    );
    assert!(tr["inputSchema"]["properties"]["translate_to"].is_object());
}

// ---------------- tools ----------------

#[test]
fn tool_get_minutes() {
    let mut h = H::new();
    let (v, e, t) = h.call("get_minutes", json!({}));
    assert!(!e);
    assert_eq!(v["plan"], "pro");
    assert_eq!(v["minutes"]["seconds"], 3600.0);
    assert!(t.contains("Captioning minutes left: 60"));
    assert!(h.log().contains(&"GET /api/me/summary".to_string()));
}

#[test]
fn tool_list_and_get_project() {
    let mut h = H::new();
    let v = h.ok("list_projects", json!({ "limit": 2 }));
    assert_eq!(v["projects"].as_array().unwrap().len(), 2);
    assert_eq!(v["projects"][0]["title"], "Diwali vlog"); // newest first
    assert_eq!(v["total"], 4);
    let v = h.ok("list_projects", json!({ "query": "podcast" }));
    assert_eq!(v["projects"][0]["id"], 2);
    assert!(h
        .log()
        .iter()
        .any(|l| l.contains("where%5Btitle%5D%5Blike%5D=podcast")
            || l.contains("where[title][like]=podcast")));

    let v = h.ok("get_project", json!({ "project_id": 1 }));
    assert_eq!(v["word_count"], 5);
    assert_eq!(v["auto_trim_plan"]["cut_count"], 2);
    assert_eq!(v["timeline"]["lanes"][0]["clips"][0]["src"], "u/7/u1-a.mp4");
    assert_eq!(v["timeline_customised"], false);
    let t = h.err("get_project", json!({ "project_id": "999" }));
    assert!(t.contains("not found"));
    let t = h.err("get_project", json!({ "project_id": "../etc" }));
    assert!(t.contains("not a valid id"));
}

#[test]
fn tool_create_project_from_url_uploads_real_bytes() {
    let mut h = H::new();
    let url = format!("{}/media/redirect", h.base);
    let v = h.ok("create_project_from_url", json!({ "url": url, "title": "From link", "language": "ta", "auto_trim": true, "start_transcription": true }));
    let pid = v["project_id"].as_str().unwrap().to_string();
    assert_eq!(v["bytes"], 10_000);
    assert_eq!(v["transcription"]["started"], true);
    let m = h.mock.lock().unwrap();
    let up = v["upload_id"].as_str().unwrap();
    assert_eq!(
        m.assembled[up],
        mock::media_bytes(),
        "bytes must arrive intact across 3 parts"
    );
    assert_eq!(m.parts[up].len(), 3);
    let p = &m.projects[&pid];
    assert_eq!(p["title"], "From link");
    assert_eq!(p["language"], "ta");
    assert_eq!(p["autoTrim"], true);
    assert_eq!(p["upload"], up);
    assert_eq!(p["status"], "queued");
    drop(m);
    // page links and private hosts are refused
    let t = h.err(
        "create_project_from_url",
        json!({ "url": format!("{}/media/page", h.base) }),
    );
    assert!(t.contains("web page"));
    let t = h.err(
        "create_project_from_url",
        json!({ "url": format!("{}/media/big", h.base) }),
    );
    assert!(t.contains("limit"));
    let strict = Server::new(Config {
        allow_private_urls: false,
        ..cfg()
    });
    let s = Session::new(VaakyaClient::new(&h.base, KEY));
    let out = tools::call(
        &s.client,
        &strict.cfg,
        "create_project_from_url",
        &json!({ "url": format!("{}/media/clip.mp4", h.base) }),
    )
    .unwrap();
    assert!(out.is_error);
    assert!(out.to_result()["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("private"));
}

#[test]
fn tool_transcribe_wait_and_errors() {
    let mut h = H::new();
    let v = h.ok("transcribe", json!({ "project_id": "2", "language": "hi", "script": "roman", "auto_trim": true, "wait_seconds": 5 }));
    assert_eq!(v["status"], "done");
    assert_eq!(v["word_count"], 5);
    let p = h.project("2");
    assert_eq!(p["language"], "hi");
    assert_eq!(p["script"], "roman");
    assert!(p["trimPlan"].is_object());
    let log = h.log();
    let patch = log
        .iter()
        .position(|l| l.starts_with("PATCH /api/projects/2"))
        .unwrap();
    let start = log
        .iter()
        .position(|l| l.starts_with("POST /api/engine/projects/2/transcribe"))
        .unwrap();
    assert!(patch < start, "settings saved before the job starts");

    // translate_to: honest refusal, nothing started
    let before = h.log().len();
    let t = h.err(
        "transcribe",
        json!({ "project_id": "2", "translate_to": "en" }),
    );
    assert!(t.contains("not available"));
    assert_eq!(
        h.log().len(),
        before,
        "no API call when translation requested"
    );

    // out of minutes → upgrade hint
    let t = h.err("transcribe", json!({ "project_id": "3" }));
    assert!(t.contains("out of minutes") && t.contains("upgrade"));
    let t = h.err("transcribe", json!({ "project_id": "2", "script": "both" }));
    assert!(t.contains("native or roman"));
}

#[test]
fn tool_get_captions_json_and_srt() {
    let mut h = H::new();
    let v = h.ok(
        "get_captions",
        json!({ "project_id": 1, "offset": 1, "limit": 2 }),
    );
    assert_eq!(v["total_words"], 5);
    assert_eq!(v["words"][0]["index"], 1);
    assert_eq!(v["words"][0]["text"], "दोस्तों");
    assert_eq!(v["next_offset"], 3);
    let v = h.ok("get_captions", json!({ "project_id": 1, "format": "srt" }));
    assert!(v["content"].as_str().unwrap().contains("नमस्ते दोस्तों"));
    let v = h.ok(
        "get_captions",
        json!({ "project_id": 1, "format": "vtt", "script": "roman" }),
    );
    assert_eq!(v["content"], "FORMAT vtt script=roman");
    let t = h.err("get_captions", json!({ "project_id": 2 }));
    assert!(t.contains("no captions"));
}

#[test]
fn tool_edit_caption_words() {
    let mut h = H::new();
    let v = h.ok(
        "edit_caption_words",
        json!({ "project_id": 1, "edits": [
            { "op": "replace", "index": 2, "text": "आज़", "expect": "आज" },
            { "op": "delete", "index": 4 },
            { "op": "insert", "index": -1, "text": "हेलो", "start": 0.0, "end": 0.1 }
        ]}),
    );
    assert_eq!(v["total_words"], 5);
    let w = h.project("1")["words"].clone();
    assert_eq!(w[0]["text"], "हेलो");
    assert_eq!(w[3]["text"], "आज़");
    assert_eq!(w[4]["text"], "हम");
    // safety check failure saves nothing
    let before = h.project("1")["words"].clone();
    let t = h.err("edit_caption_words", json!({ "project_id": 1, "edits": [{ "index": 0, "text": "x" }, { "index": 1, "text": "y", "expect": "wrong" }] }));
    assert!(t.contains("No changes were saved"));
    assert_eq!(h.project("1")["words"], before);
    let t = h.err(
        "edit_caption_words",
        json!({ "project_id": 1, "edits": [{ "index": 0, "start": 2.0, "end": 1.0 }] }),
    );
    assert!(t.contains("end must be after start"));
    let t = h.err(
        "edit_caption_words",
        json!({ "project_id": 1, "edits": [{ "index": 99, "text": "x" }] }),
    );
    assert!(t.contains("out of range"));
}

#[test]
fn tool_styles_fonts_and_set_style() {
    let mut h = H::new();
    let v = h.ok("list_styles", json!({ "query": "karaoke" }));
    assert_eq!(v["count"], 2);
    assert!(
        v["styles"][0].get("spec").is_none(),
        "large spec is stripped"
    );
    let v = h.ok("search_fonts", json!({ "query": "", "script": "taml" }));
    assert_eq!(v["fonts"][0]["family"], "Anek Tamil");
    let v = h.ok("set_style", json!({ "project_id": 1, "preset": "bold-pop", "font": "mukta", "overrides": { "size": 0.07 } }));
    assert_eq!(v["style_preset"], "bold-pop");
    let p = h.project("1");
    assert_eq!(p["stylePreset"], "bold-pop");
    assert_eq!(p["font"], "Mukta");
    assert_eq!(p["styleOverrides"]["size"], 0.07);
    assert!(h
        .err("set_style", json!({ "project_id": 1, "preset": "made-up" }))
        .contains("list_styles"));
    assert!(h
        .err(
            "set_style",
            json!({ "project_id": 1, "font": "Comic Sans" })
        )
        .contains("search_fonts"));
    assert!(h
        .err("set_style", json!({ "project_id": 1 }))
        .contains("Give a preset"));
}

#[test]
fn tool_auto_trim_preview_and_apply() {
    let mut h = H::new();
    let v = h.ok("auto_trim", json!({ "project_id": 1, "mode": "preview" }));
    assert_eq!(v["plan"]["cut_count"], 2);
    assert_eq!(v["plan"]["active_count"], 1);
    assert_eq!(v["plan"]["seconds_removed"], 1.1);
    let v = h.ok("auto_trim", json!({ "project_id": 1, "mode": "apply" }));
    assert_eq!(v["plan"]["active_count"], 2);
    let toggles = h.log().iter().filter(|l| l.contains("trim-toggle")).count();
    assert_eq!(toggles, 1, "only the inactive cut is toggled");
    let v = h.ok(
        "auto_trim",
        json!({ "project_id": 1, "mode": "apply", "restore_ids": [1] }),
    );
    assert_eq!(v["plan"]["active_count"], 1);
    assert_eq!(h.project("1")["trimPlan"]["cuts"][0]["active"], false);
    assert!(h
        .err(
            "auto_trim",
            json!({ "project_id": 1, "mode": "apply", "cut_ids": [9] })
        )
        .contains("not in this project"));
    assert!(h
        .err("auto_trim", json!({ "project_id": 2, "mode": "preview" }))
        .contains("Run transcribe first"));
    // captions but no plan: planned from the transcript, then applied
    let v = h.ok(
        "auto_trim",
        json!({ "project_id": 4, "mode": "apply", "cut_ids": [2] }),
    );
    assert_eq!(v["plan"]["active_count"], 2);
    assert!(h
        .log()
        .iter()
        .any(|l| l == "POST /api/engine/projects/4/trim-plan"));
    // replan discards earlier choices
    let v = h.ok(
        "auto_trim",
        json!({ "project_id": 1, "mode": "preview", "replan": true }),
    );
    assert_eq!(v["plan"]["active_count"], 1);
}

#[test]
fn tools_timeline_edits() {
    let mut h = H::new();
    // add clip from another project, then from an upload
    let v = h.ok("timeline_add_clip", json!({ "project_id": 1, "source_project_id": 2, "in": 1, "out": 9, "transition": "fade", "transition_duration": 0.4 }));
    let c1 = v["clip_id"].as_str().unwrap().to_string();
    let tl = h.project("1")["timeline"].clone();
    let video = &tl["tracks"][0]["clips"];
    assert_eq!(video[0]["id"], "main");
    assert_eq!(video[1]["src"], "u/7/u2-b.mp4");
    assert_eq!(video[1]["transition"]["kind"], "fade");
    h.ok(
        "timeline_add_clip",
        json!({ "project_id": 1, "source_upload_id": "u1", "position": 0 }),
    );
    assert_eq!(
        h.project("1")["timeline"]["tracks"][0]["clips"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert!(h
        .err(
            "timeline_add_clip",
            json!({ "project_id": 1, "source_upload_id": "u3" })
        )
        .contains("not finished"));
    assert!(h
        .err(
            "timeline_add_clip",
            json!({ "project_id": 1, "source_upload_id": "u1", "transition": "explode" })
        )
        .contains("Unknown transition"));

    // music: list, add, unknown
    let v = h.ok("timeline_add_music", json!({ "project_id": 1 }));
    assert_eq!(v["tracks"].as_array().unwrap().len(), 2);
    let v = h.ok(
        "timeline_add_music",
        json!({ "project_id": 1, "track_id": "chai-morning", "volume": 0.25 }),
    );
    let m1 = v["clip_id"].as_str().unwrap().to_string();
    let music = h.project("1")["timeline"]["tracks"][1].clone();
    assert_eq!(music["kind"], "music");
    assert_eq!(music["clips"][0]["src"], "library/music/chai-morning.m4a");
    assert_eq!(music["clips"][0]["volume"], 0.25);
    assert!(h
        .err(
            "timeline_add_music",
            json!({ "project_id": 1, "track_id": "nope" })
        )
        .contains("chai-morning"));

    // text
    let v = h.ok("timeline_add_text", json!({ "project_id": 1, "text": "Subscribe!", "start": 1, "end": 4, "color": "#ffcc00", "y": 0.8 }));
    let t1 = v["clip_id"].as_str().unwrap().to_string();
    assert!(h
        .err(
            "timeline_add_text",
            json!({ "project_id": 1, "text": "x", "start": 3, "end": 2 })
        )
        .contains("after start"));

    // split / trim / speed / volume
    let v = h.ok(
        "timeline_split",
        json!({ "project_id": 1, "clip_id": c1, "at": 2.0 }),
    );
    assert_eq!(v["project_id"], "1");
    let clips = h.project("1")["timeline"]["tracks"][0]["clips"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(clips.len(), 4);
    let li = clips.iter().position(|c| c["id"] == c1.as_str()).unwrap();
    assert_eq!(clips[li]["out"], 3.0);
    assert_eq!(clips[li + 1]["in"], 3.0);
    assert!(clips[li + 1].get("transition").is_none());
    h.ok(
        "timeline_trim",
        json!({ "project_id": 1, "clip_id": c1, "in": 1.5 }),
    );
    let text_trim = h.ok(
        "timeline_trim",
        json!({ "project_id": 1, "clip_id": t1, "start": 0.5, "end": 3.0 }),
    );
    assert!(text_trim["timeline"]["lanes"].is_array());
    h.ok(
        "timeline_speed",
        json!({ "project_id": 1, "clip_id": c1, "speed": 1.5 }),
    );
    h.ok(
        "timeline_volume",
        json!({ "project_id": 1, "clip_id": m1, "volume": 0.1 }),
    );
    h.ok(
        "timeline_volume",
        json!({ "project_id": 1, "lane": "music", "muted": true }),
    );
    let tl = h.project("1")["timeline"].clone();
    let c = tl["tracks"][0]["clips"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == c1.as_str())
        .unwrap()
        .clone();
    assert_eq!(c["in"], 1.5);
    assert_eq!(c["speed"], 1.5);
    assert_eq!(tl["tracks"][1]["muted"], true);
    assert_eq!(tl["tracks"][1]["clips"][0]["volume"], 0.1);
    let txt = tl["tracks"][2]["clips"][0].clone();
    assert_eq!(
        (txt["start"].as_f64(), txt["end"].as_f64()),
        (Some(0.5), Some(3.0))
    );
    assert!(h
        .err(
            "timeline_speed",
            json!({ "project_id": 1, "clip_id": c1, "speed": 10 })
        )
        .contains("0.25"));
    assert!(h
        .err(
            "timeline_speed",
            json!({ "project_id": 1, "clip_id": t1, "speed": 2 })
        )
        .contains("no speed"));
    assert!(h
        .err(
            "timeline_split",
            json!({ "project_id": 1, "clip_id": "ghost", "at": 1 })
        )
        .contains("No clip"));
    assert!(h
        .err("timeline_volume", json!({ "project_id": 1 }))
        .contains("clip_id + volume"));
}

#[test]
fn tools_export_and_status() {
    let mut h = H::new();
    let v = h.ok("export", json!({ "project_id": 1, "format": "mp4", "resolution": 2160, "fps": 60, "quality": "high", "idempotency_key": "k1" }));
    let rid = v["export_id"].as_str().unwrap().to_string();
    assert_eq!(v["status"], "queued");
    let body = h
        .mock
        .lock()
        .unwrap()
        .bodies
        .iter()
        .find(|(k, _)| k.ends_with("/render"))
        .unwrap()
        .1
        .clone();
    assert_eq!(
        body["export"],
        json!({ "container": "mp4", "codec": "h264", "resolution": 2160, "fps": 60, "quality": "high" })
    );
    assert_eq!(body["idempotencyKey"], "k1");
    let (_, e, t) = h.call(
        "get_export_status",
        json!({ "project_id": 1, "export_id": rid }),
    );
    assert!(!e && t.contains("running"));
    let (v, e, t) = h.call(
        "get_export_status",
        json!({ "project_id": 1, "export_id": rid }),
    );
    assert!(!e, "{t}");
    assert_eq!(v["status"], "done");
    assert!(t.contains("1080x1920") && t.contains("cloud export limit"));
    assert!(v["download_url"]
        .as_str()
        .unwrap()
        .ends_with(&format!("/api/engine/projects/1/renders/{rid}/file")));
    assert!(h
        .err(
            "get_export_status",
            json!({ "project_id": 1, "export_id": "r-none" })
        )
        .contains("not found"));
    let t = h.err("export", json!({ "project_id": 1, "format": "mov_prores" }));
    assert!(t.contains("Upgrade") || t.contains("upgrade"));
    assert!(h
        .err("export", json!({ "project_id": 1, "resolution": 999 }))
        .contains("resolution"));
}

#[test]
fn resources_and_prompts() {
    let mut h = H::new();
    let r = h.rpc("resources/list", json!({}));
    let list = r["result"]["resources"].as_array().unwrap();
    assert_eq!(list.len(), 2, "only finished projects");
    assert_eq!(list[0]["uri"], "vaakya://projects/1/captions.srt");
    let r = h.rpc("resources/templates/list", json!({}));
    assert_eq!(
        r["result"]["resourceTemplates"][0]["uriTemplate"],
        "vaakya://projects/{project_id}/captions.srt"
    );
    let r = h.rpc(
        "resources/read",
        json!({ "uri": "vaakya://projects/1/captions.srt" }),
    );
    let c = &r["result"]["contents"][0];
    assert_eq!(c["mimeType"], "application/x-subrip");
    assert!(c["text"]
        .as_str()
        .unwrap()
        .starts_with("1\n00:00:00,000 --> "));
    let r = h.rpc(
        "resources/read",
        json!({ "uri": "vaakya://projects/999/captions.srt" }),
    );
    assert_eq!(r["error"]["code"], -32002);
    let r = h.rpc("resources/read", json!({ "uri": "file:///etc/passwd" }));
    assert_eq!(r["error"]["code"], -32002);

    let r = h.rpc("prompts/list", json!({}));
    assert_eq!(r["result"]["prompts"].as_array().unwrap().len(), 2);
    let r = h.rpc("prompts/get", json!({ "name": "caption_video", "arguments": { "url": "https://x.y/a.mp4", "language": "te" } }));
    let text = r["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains("https://x.y/a.mp4") && text.contains("language=te"));
    let r = h.rpc(
        "prompts/get",
        json!({ "name": "proofread_captions", "arguments": {} }),
    );
    assert_eq!(r["error"]["code"], -32602);
}

// ---------------- auth ----------------

#[test]
fn auth_failures_are_reported_not_faked() {
    let mut h = H::new_with_key(mock::BAD_KEY);
    let t = h.err("get_minutes", json!({}));
    assert!(
        t.contains("did not accept this API key") && t.contains("Settings"),
        "{t}"
    );
    let t = h.err("list_projects", json!({}));
    assert!(t.contains("HTTP 401"));
    let r = h.rpc("resources/list", json!({}));
    assert!(r["error"]["message"].as_str().unwrap().contains("API key"));

    // read-only (Free) key: reads work, writes get the API's upgrade message
    let mut ro = H::new_with_key(RO_KEY);
    ro.ok("list_projects", json!({}));
    let t = ro.err(
        "set_style",
        json!({ "project_id": 1, "preset": "bold-pop" }),
    );
    assert!(t.contains("read-only") && t.contains("upgrade"), "{t}");
    assert_eq!(ro.project("1")["stylePreset"], "plain-speak");
}

// ---------------- transports ----------------

#[test]
fn stdio_transport_binary() {
    let (base, _m) = mock::start();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_vaakya-mcp"))
        .env("VAAKYA_API_URL", &base)
        .env("VAAKYA_API_KEY", KEY)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut send = |v: Value| {
        writeln!(stdin, "{v}").unwrap();
        stdin.flush().unwrap();
    };
    let mut recv = || {
        let mut l = String::new();
        out.read_line(&mut l).unwrap();
        serde_json::from_str::<Value>(&l).unwrap_or_else(|e| panic!("bad line {l:?}: {e}"))
    };
    send(
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
    );
    assert_eq!(recv()["result"]["protocolVersion"], "2025-06-18");
    send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    send(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }));
    assert_eq!(recv()["result"]["tools"].as_array().unwrap().len(), 20);
    send(
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "get_minutes", "arguments": {} } }),
    );
    let r = recv();
    assert_eq!(r["id"], 3);
    assert_eq!(r["result"]["structuredContent"]["plan"], "pro");
    // garbage line → parse error, server keeps going
    writeln!(stdin, "{{not json").unwrap();
    stdin.flush().unwrap();
    let r = recv();
    assert_eq!(r["error"]["code"], -32700);
    writeln!(stdin, "[]").unwrap();
    stdin.flush().unwrap();
    assert_eq!(recv()["error"]["code"], -32600);
    drop(stdin);
    let st = child.wait().unwrap();
    assert!(st.success());
    let mut err = String::new();
    std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut err).unwrap();
    assert!(!err.contains(KEY), "key must never be logged");
}

#[test]
fn stdio_binary_refuses_missing_key() {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_vaakya-mcp"))
        .env("VAAKYA_API_URL", "http://127.0.0.1:9")
        .env_remove("VAAKYA_API_KEY")
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("VAAKYA_API_KEY"));
}

fn start_http(base: &str, origins: Vec<String>) -> String {
    let mut c = HttpConfig::new(base);
    c.allowed_origins = origins;
    let app = router(Arc::new(Server::new(cfg())), c);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            tx.send(l.local_addr().unwrap()).unwrap();
            axum::serve(l, app).await.unwrap();
        });
    });
    format!("http://{}/mcp", rx.recv().unwrap())
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into()
}

fn post(
    url: &str,
    key: Option<&str>,
    sid: Option<&str>,
    extra: &[(&str, &str)],
    body: &Value,
) -> (u16, Option<String>, Value) {
    let mut r = agent()
        .post(url)
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json");
    if let Some(k) = key {
        r = r.header("authorization", &format!("Bearer {k}"));
    }
    if let Some(s) = sid {
        r = r
            .header("mcp-session-id", s)
            .header("mcp-protocol-version", "2025-06-18");
    }
    for (k, v) in extra {
        r = r.header(*k, *v);
    }
    let mut resp = r.send(body.to_string().as_bytes()).unwrap();
    let st = resp.status().as_u16();
    let sid = resp
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let text = resp.body_mut().read_to_string().unwrap_or_default();
    (st, sid, serde_json::from_str(&text).unwrap_or(Value::Null))
}

#[test]
fn http_transport_streamable() {
    let (base, _m) = mock::start();
    let url = start_http(&base, vec!["https://claude.ai".into()]);
    let init = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } });

    // auth failures
    let (st, _, v) = post(&url, None, None, &[], &init);
    assert_eq!(st, 401);
    assert!(v["error"]["message"].as_str().unwrap().contains("API key"));
    let (st, _, _) = post(&url, Some("sk-not-vaakya"), None, &[], &init);
    assert_eq!(st, 401);
    let (st, _, v) = post(&url, Some(mock::BAD_KEY), None, &[], &init);
    assert_eq!(st, 401, "key checked against the API at initialize: {v}");

    // origin check
    let (st, _, _) = post(
        &url,
        Some(KEY),
        None,
        &[("origin", "https://evil.example")],
        &init,
    );
    assert_eq!(st, 403);
    let (st, _, _) = post(
        &url,
        Some(KEY),
        None,
        &[("origin", "https://claude.ai")],
        &init,
    );
    assert_eq!(st, 200);

    // session
    let (st, sid, v) = post(&url, Some(KEY), None, &[], &init);
    assert_eq!(st, 200);
    assert_eq!(v["result"]["protocolVersion"], "2025-06-18");
    let sid = sid.expect("Mcp-Session-Id");
    let (st, _, _) = post(
        &url,
        Some(KEY),
        Some(&sid),
        &[],
        &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    );
    assert_eq!(st, 202);
    let (st, _, v) = post(
        &url,
        Some(KEY),
        Some(&sid),
        &[],
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
    );
    assert_eq!(st, 200);
    assert_eq!(v["result"]["tools"].as_array().unwrap().len(), 20);
    let (st, _, v) = post(
        &url,
        Some(KEY),
        Some(&sid),
        &[],
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "get_project", "arguments": { "project_id": 1 } } }),
    );
    assert_eq!(st, 200);
    assert_eq!(v["result"]["structuredContent"]["title"], "Diwali vlog");

    // missing / unknown session, wrong key for session, bad protocol header, batch
    let (st, _, _) = post(
        &url,
        Some(KEY),
        None,
        &[],
        &json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }),
    );
    assert_eq!(st, 400);
    let (st, _, _) = post(
        &url,
        Some(KEY),
        Some("deadbeef"),
        &[],
        &json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/list" }),
    );
    assert_eq!(st, 404);
    let (st, _, _) = post(
        &url,
        Some(RO_KEY),
        Some(&sid),
        &[],
        &json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/list" }),
    );
    assert_eq!(st, 403);
    let mut r = agent()
        .post(&url)
        .header("authorization", &format!("Bearer {KEY}"))
        .header("mcp-session-id", &sid)
        .header("mcp-protocol-version", "1999-01-01")
        .header("content-type", "application/json")
        .send(
            json!({ "jsonrpc": "2.0", "id": 7, "method": "ping" })
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    assert_eq!(r.status().as_u16(), 400);
    let _ = r.body_mut().read_to_string();
    let (st, _, _) = post(
        &url,
        Some(KEY),
        Some(&sid),
        &[],
        &json!([{ "jsonrpc": "2.0", "id": 8, "method": "ping" }]),
    );
    assert_eq!(st, 400);
    let (st, _, v) = post(&url, Some(KEY), Some(&sid), &[], &json!({ "oops": true }));
    assert_eq!(st, 400);
    assert_eq!(v["error"]["code"], -32600);

    // GET has no stream; DELETE ends the session
    let r = agent()
        .get(&url)
        .header("authorization", &format!("Bearer {KEY}"))
        .call()
        .unwrap();
    assert_eq!(r.status().as_u16(), 405);
    let r = agent()
        .delete(&url)
        .header("authorization", &format!("Bearer {KEY}"))
        .header("mcp-session-id", &sid)
        .call()
        .unwrap();
    assert_eq!(r.status().as_u16(), 204);
    let (st, _, _) = post(
        &url,
        Some(KEY),
        Some(&sid),
        &[],
        &json!({ "jsonrpc": "2.0", "id": 9, "method": "ping" }),
    );
    assert_eq!(st, 404);
}
