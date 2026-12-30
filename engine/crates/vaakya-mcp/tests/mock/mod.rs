//! A local stand-in for the Vaakya app API (Payload routes the MCP server uses), with the same
//! auth rules (Bearer personal key, read-only keys refused on writes) and response shapes.
//! It records every request so tests can assert what the MCP server really sent.

#![allow(dead_code)]

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const KEY: &str = "vk_0123456789ab_abcdefghijklmnopqrstuvwx";
pub const RO_KEY: &str = "vk_bbbbbbbbbbbb_abcdefghijklmnopqrstuvwx";
pub const BAD_KEY: &str = "vk_ffffffffffff_abcdefghijklmnopqrstuvwx";
pub const PART: usize = 4096;

pub fn media_bytes() -> Vec<u8> {
    (0..10_000u32).map(|i| (i * 7 % 251) as u8).collect()
}

#[derive(Default)]
pub struct Mock {
    pub projects: HashMap<String, Value>,
    pub uploads: HashMap<String, Value>,
    pub parts: HashMap<String, HashMap<u64, Vec<u8>>>,
    pub assembled: HashMap<String, Vec<u8>>,
    pub renders: HashMap<String, (Value, u32)>,
    pub sync_calls: HashMap<String, u32>,
    pub log: Vec<String>,
    pub bodies: Vec<(String, Value)>,
    pub next: u64,
}

fn words() -> Value {
    json!([
        { "text": "नमस्ते", "start": 0.0, "end": 0.5, "prob": 0.9 },
        { "text": "दोस्तों", "start": 0.5, "end": 1.0, "prob": 0.9 },
        { "text": "आज", "start": 1.2, "end": 1.4, "prob": 0.9 },
        { "text": "हम", "start": 1.4, "end": 1.6, "prob": 0.9 },
        { "text": "बात", "start": 1.6, "end": 2.0, "prob": 0.9 }
    ])
}

fn trim_plan() -> Value {
    json!({ "duration": 12.5, "cuts": [
        { "id": 1, "start": 2.0, "end": 3.1, "reason": "silence", "words": [], "detail": "1.1 s pause", "confidence": 0.95, "active": true },
        { "id": 2, "start": 5.0, "end": 5.4, "reason": "filler", "words": [3], "detail": "“umm”", "confidence": 0.8, "active": false }
    ]})
}

impl Mock {
    pub fn seed() -> Self {
        let mut m = Mock {
            next: 100,
            ..Default::default()
        };
        m.uploads.insert("u1".into(), json!({ "id": "u1", "status": "complete", "filename": "a.mp4", "enginePath": "u/7/u1-a.mp4" }));
        m.uploads.insert("u2".into(), json!({ "id": "u2", "status": "complete", "filename": "b.mp4", "enginePath": "u/7/u2-b.mp4" }));
        m.uploads.insert(
            "u3".into(),
            json!({ "id": "u3", "status": "uploading", "filename": "c.mp4" }),
        );
        m.projects.insert("1".into(), json!({ "id": 1, "title": "Diwali vlog", "status": "done", "language": "hi", "script": "native", "upload": "u1", "words": words(), "trimPlan": trim_plan(), "stylePreset": "plain-speak", "durationSec": 12.5, "timeline": null, "renders": [], "updatedAt": "2026-12-24T10:00:00Z" }));
        m.projects.insert("2".into(), json!({ "id": 2, "title": "Podcast clip", "status": "draft", "upload": "u2", "timeline": null, "renders": [], "updatedAt": "2026-12-23T10:00:00Z" }));
        m.projects.insert("4".into(), json!({ "id": 4, "title": "No plan yet", "status": "done", "upload": "u1", "words": words(), "timeline": null, "renders": [], "updatedAt": "2026-12-21T10:00:00Z" }));
        m.projects.insert("3".into(), json!({ "id": 3, "title": "broke", "status": "draft", "upload": "u2", "timeline": null, "renders": [], "updatedAt": "2026-12-22T10:00:00Z" }));
        m
    }
}

pub type M = Arc<Mutex<Mock>>;

fn j(status: StatusCode, v: Value) -> Response {
    (status, axum::Json(v)).into_response()
}

fn err(status: StatusCode, msg: &str) -> Response {
    j(status, json!({ "error": msg }))
}

fn query(uri: &Uri) -> HashMap<String, String> {
    uri.query()
        .unwrap_or("")
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .map(|(k, v)| (pct_decode(k), pct_decode(v)))
        .collect()
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(x) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(x);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn expand(m: &Mock, p: &Value, depth: u32) -> Value {
    let mut p = p.clone();
    if depth >= 1 {
        if let Some(u) = p.get("upload").and_then(Value::as_str) {
            if let Some(up) = m.uploads.get(u) {
                p["upload"] = up.clone();
            }
        }
    }
    p
}

/// Local test servers must not go through a corporate/sandbox HTTP proxy (ureq honours
/// HTTP(S)_PROXY and NO_PROXY, as it should in production).
pub fn no_proxy_for_loopback() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let cur = std::env::var("NO_PROXY").unwrap_or_default();
        let v = if cur.is_empty() {
            "127.0.0.1,localhost".to_string()
        } else {
            format!("{cur},127.0.0.1,localhost")
        };
        std::env::set_var("NO_PROXY", &v);
        std::env::set_var("no_proxy", &v);
    });
}

pub fn start() -> (String, M) {
    no_proxy_for_loopback();
    let m: M = Arc::new(Mutex::new(Mock::seed()));
    let (tx, rx) = std::sync::mpsc::channel();
    let m2 = m.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            tx.send(l.local_addr().unwrap()).unwrap();
            axum::serve(l, Router::new().fallback(handler).with_state(m2))
                .await
                .unwrap();
        });
    });
    (format!("http://{}", rx.recv().unwrap()), m)
}

async fn handler(
    State(m): State<M>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = uri.path().to_string();
    let seg: Vec<&str> = path.trim_matches('/').split('/').collect();
    // public media for create_project_from_url
    if seg.first() == Some(&"media") {
        return match seg.get(1).copied() {
            Some("clip.mp4") => ([("content-type", "video/mp4")], media_bytes()).into_response(),
            Some("page") => (
                [("content-type", "text/html; charset=utf-8")],
                "<html>watch</html>",
            )
                .into_response(),
            Some("redirect") => {
                (StatusCode::FOUND, [("location", "/media/clip.mp4")]).into_response()
            }
            Some("big") => ([("content-type", "video/mp4")], vec![0u8; 3 << 20]).into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        };
    }
    let mut g = m.lock().unwrap();
    g.log.push(format!("{} {}", method, uri));
    let bodyv: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    if !bodyv.is_null() {
        g.bodies
            .push((format!("{} {}", method, path), bodyv.clone()));
    }
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let key = auth.strip_prefix("Bearer ").unwrap_or("");
    if key != KEY && key != RO_KEY {
        return err(StatusCode::UNAUTHORIZED, "Please sign in.");
    }
    if key == RO_KEY && method != Method::GET {
        return j(
            StatusCode::FORBIDDEN,
            json!({ "error": "This API key is read-only on the Free plan. Upgrade to edit with Claude or other MCP clients.", "upgrade": true }),
        );
    }
    if seg.first() != Some(&"api") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let q = query(&uri);
    let s: Vec<&str> = seg[1..].to_vec();
    match (method.as_str(), s.as_slice()) {
        ("GET", ["me", "summary"]) => j(
            StatusCode::OK,
            json!({ "plan": "pro", "minutes": { "seconds": 3600.0 }, "cloudExport": { "seconds": 1800.0 }, "storage": { "usedBytes": 1024, "quotaBytes": 1073741824 }, "limits": {} }),
        ),
        ("GET", ["projects"]) => {
            let mut docs: Vec<Value> = g.projects.values().cloned().collect();
            docs.sort_by(|a, b| b["updatedAt"].as_str().cmp(&a["updatedAt"].as_str()));
            if let Some(t) = q.get("where[title][like]") {
                docs.retain(|p| {
                    p["title"]
                        .as_str()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&t.to_lowercase())
                });
            }
            if let Some(st) = q.get("where[status][equals]") {
                docs.retain(|p| p["status"].as_str() == Some(st.as_str()));
            }
            let limit: usize = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(10);
            let total = docs.len();
            docs.truncate(limit);
            j(
                StatusCode::OK,
                json!({ "docs": docs, "totalDocs": total, "page": 1, "totalPages": 1, "hasNextPage": false }),
            )
        }
        ("POST", ["projects"]) => {
            g.next += 1;
            let id = g.next;
            let mut p = bodyv.clone();
            p["id"] = json!(id);
            p["status"] = json!("draft");
            p["updatedAt"] = json!("2026-12-24T12:00:00Z");
            g.projects.insert(id.to_string(), p.clone());
            j(
                StatusCode::CREATED,
                json!({ "doc": p, "message": "Project successfully created." }),
            )
        }
        ("GET", ["projects", id]) => match g.projects.get(*id) {
            Some(p) => {
                let d = q.get("depth").and_then(|d| d.parse().ok()).unwrap_or(2);
                j(StatusCode::OK, expand(&g, p, d))
            }
            None => j(
                StatusCode::NOT_FOUND,
                json!({ "errors": [{ "message": "Not Found" }] }),
            ),
        },
        ("PATCH", ["projects", id]) => {
            let Some(p) = g.projects.get_mut(*id) else {
                return j(
                    StatusCode::NOT_FOUND,
                    json!({ "errors": [{ "message": "Not Found" }] }),
                );
            };
            for (k, v) in bodyv.as_object().cloned().unwrap_or_default() {
                p[k] = v;
            }
            p["updatedAt"] = json!("2026-12-24T13:00:00Z");
            let doc = p.clone();
            j(
                StatusCode::OK,
                json!({ "doc": doc, "message": "Updated successfully." }),
            )
        }
        ("POST", ["media-uploads"]) => {
            let size = bodyv["size"].as_u64().unwrap_or(0);
            if size == 0 {
                return err(StatusCode::BAD_REQUEST, "Empty file.");
            }
            g.next += 1;
            let id = format!("up{}", g.next);
            let total = size.div_ceil(PART as u64);
            g.uploads.insert(id.clone(), json!({ "id": id, "status": "uploading", "filename": bodyv["filename"], "mime": bodyv["mime"], "size": size, "totalParts": total }));
            j(
                StatusCode::CREATED,
                json!({ "id": id, "partSize": PART, "totalParts": total, "received": [], "direct": false }),
            )
        }
        ("PUT", ["media-uploads", id, "parts", n]) => {
            let Some(u) = g.uploads.get(*id).cloned() else {
                return err(StatusCode::NOT_FOUND, "Upload not found.");
            };
            let n: u64 = n.parse().unwrap_or(0);
            let total = u["totalParts"].as_u64().unwrap();
            let size = u["size"].as_u64().unwrap();
            let expected = if n < total {
                PART as u64
            } else {
                size - PART as u64 * (total - 1)
            };
            if n < 1 || n > total || body.len() as u64 != expected {
                return err(StatusCode::BAD_REQUEST, "bad part");
            }
            g.parts
                .entry(id.to_string())
                .or_default()
                .insert(n, body.to_vec());
            j(
                StatusCode::OK,
                json!({ "n": n, "received": g.parts[*id].len(), "totalParts": total }),
            )
        }
        ("POST", ["media-uploads", id, "complete"]) => {
            let Some(u) = g.uploads.get(*id).cloned() else {
                return err(StatusCode::NOT_FOUND, "Upload not found.");
            };
            let total = u["totalParts"].as_u64().unwrap();
            let parts = g.parts.get(*id).cloned().unwrap_or_default();
            if (1..=total).any(|n| !parts.contains_key(&n)) {
                return err(StatusCode::CONFLICT, "Upload incomplete");
            }
            let all: Vec<u8> = (1..=total).flat_map(|n| parts[&n].clone()).collect();
            g.assembled.insert(id.to_string(), all);
            let done = json!({ "id": id, "status": "complete", "filename": u["filename"], "size": u["size"], "enginePath": format!("u/7/{id}-{}", u["filename"].as_str().unwrap_or("")), "probe": { "duration": 12.5, "width": 1080, "height": 1920 }, "error": null });
            g.uploads.insert(id.to_string(), done.clone());
            j(StatusCode::OK, done)
        }
        ("GET", ["media-uploads", id]) => match g.uploads.get(*id) {
            Some(u) => j(StatusCode::OK, u.clone()),
            None => err(StatusCode::NOT_FOUND, "Upload not found."),
        },
        ("GET", ["engine", "styles"]) => {
            let all = vec![
                json!({ "id": "bold-pop", "name": "Bold Pop", "group": "bold", "group_label": "Bold", "description": "Big white words, yellow active word", "tags": ["bold", "karaoke"], "font": "Anek Devanagari", "spec": { "huge": true } }),
                json!({ "id": "karaoke-glow", "name": "Karaoke Glow", "group": "karaoke", "group_label": "Karaoke", "description": "Glowing active word", "tags": ["karaoke"], "font": "Mukta", "spec": {} }),
                json!({ "id": "plain-speak", "name": "Plain Speak", "group": "minimal", "group_label": "Minimal", "description": "Clean", "tags": ["minimal"], "font": "Noto Sans", "spec": {} }),
            ];
            let qq = q.get("q").cloned().unwrap_or_default().to_lowercase();
            let st: Vec<Value> = all
                .into_iter()
                .filter(|s| qq.is_empty() || s.to_string().to_lowercase().contains(&qq))
                .collect();
            j(
                StatusCode::OK,
                json!({ "count": st.len(), "groups": [], "styles": st }),
            )
        }
        ("GET", ["engine", "fonts"]) => {
            let all = vec![
                json!({ "id": "mukta", "family": "Mukta", "group": "sans", "category": "sans-serif", "scripts": ["deva", "latn"], "licence": "OFL-1.1", "variable": false, "weights": [200, 800], "files": [] }),
                json!({ "id": "anek-tamil", "family": "Anek Tamil", "group": "sans", "category": "sans-serif", "scripts": ["taml", "latn"], "licence": "OFL-1.1", "variable": true, "weights": [100, 800], "files": [] }),
            ];
            let qq = q.get("q").cloned().unwrap_or_default().to_lowercase();
            let sc = q.get("script").cloned();
            let f: Vec<Value> = all
                .into_iter()
                .filter(|f| {
                    qq.is_empty() || f["family"].as_str().unwrap().to_lowercase().contains(&qq)
                })
                .filter(|f| {
                    sc.as_ref()
                        .map(|s| f["scripts"].as_array().unwrap().iter().any(|x| x == s))
                        .unwrap_or(true)
                })
                .collect();
            j(
                StatusCode::OK,
                json!({ "count": f.len(), "total": 2, "fonts": f }),
            )
        }
        ("GET", ["library", "music"]) => j(
            StatusCode::OK,
            json!({ "tracks": [
                { "id": "chai-morning", "title": "Chai Morning", "mood": "warm, light", "bpm": 92, "duration": 32, "licence": "CC0-1.0", "enginePath": "library/music/chai-morning.m4a" },
                { "id": "neon-auto", "title": "Neon Auto", "mood": "upbeat", "bpm": 120, "duration": 32, "licence": "CC0-1.0", "enginePath": "library/music/neon-auto.m4a" }
            ]}),
        ),
        ("POST", ["engine", "projects", id, "transcribe"]) => {
            let Some(p) = g.projects.get_mut(*id) else {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            };
            if p["title"] == "broke" {
                return j(
                    StatusCode::PAYMENT_REQUIRED,
                    json!({ "error": "You're out of minutes. Top up or upgrade to keep going.", "upgrade": true }),
                );
            }
            p["status"] = json!("queued");
            p["engineJobId"] = json!(format!("job-{id}"));
            j(
                StatusCode::ACCEPTED,
                json!({ "jobId": format!("job-{id}") }),
            )
        }
        ("POST", ["engine", "projects", id, "sync"]) => {
            let n = {
                let c = g.sync_calls.entry(id.to_string()).or_insert(0);
                *c += 1;
                *c
            };
            let Some(p) = g.projects.get_mut(*id) else {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            };
            if p["status"] == "done" {
                return j(StatusCode::OK, json!({ "status": "done", "error": null }));
            }
            if n < 2 {
                p["status"] = json!("processing");
            } else {
                p["status"] = json!("done");
                p["words"] = words();
                p["durationSec"] = json!(12.5);
                if p["autoTrim"] == true {
                    p["trimPlan"] = trim_plan();
                }
            }
            let st = p["status"].clone();
            j(StatusCode::OK, json!({ "status": st, "error": null }))
        }
        ("POST", ["engine", "projects", id, "trim-toggle"]) => {
            let Some(p) = g.projects.get_mut(*id) else {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            };
            if p["trimPlan"].is_null() {
                return err(StatusCode::CONFLICT, "Run Auto Trim first.");
            }
            let cid = bodyv["cutId"].as_i64();
            let active = bodyv["active"].as_bool().unwrap_or(false);
            for c in p["trimPlan"]["cuts"].as_array_mut().unwrap() {
                if c["id"].as_i64() == cid {
                    c["active"] = json!(active);
                }
            }
            let plan = p["trimPlan"].clone();
            j(StatusCode::OK, json!({ "trimPlan": plan }))
        }
        ("POST", ["engine", "projects", id, "trim-plan"]) => {
            let Some(p) = g.projects.get_mut(*id) else {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            };
            if p["words"].as_array().map(|w| w.is_empty()).unwrap_or(true) {
                return err(
                    StatusCode::CONFLICT,
                    "Generate captions first — Auto Trim reads the words.",
                );
            }
            p["trimPlan"] = trim_plan();
            p["autoTrim"] = json!(true);
            let plan = p["trimPlan"].clone();
            j(StatusCode::OK, json!({ "trimPlan": plan }))
        }
        ("POST", ["engine", "projects", id, "export-captions"]) => {
            let Some(p) = g.projects.get(*id) else {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            };
            let w = p["words"].as_array().cloned().unwrap_or_default();
            if w.is_empty() {
                return err(
                    StatusCode::CONFLICT,
                    "No captions yet. Generate captions first.",
                );
            }
            let fmt = bodyv["format"].as_str().unwrap_or("srt");
            let text = if fmt == "srt" {
                let line: Vec<&str> = w.iter().filter_map(|x| x["text"].as_str()).collect();
                format!("1\n00:00:00,000 --> 00:00:02,000\n{}\n", line.join(" "))
            } else {
                format!(
                    "FORMAT {fmt} script={}",
                    bodyv["script"].as_str().unwrap_or("")
                )
            };
            ([("content-type", "text/plain; charset=utf-8")], text).into_response()
        }
        ("POST", ["engine", "projects", id, "render"]) => {
            if !g.projects.contains_key(*id) {
                return err(StatusCode::NOT_FOUND, "Project not found.");
            }
            if bodyv["export"]["codec"] == "prores" {
                return j(
                    StatusCode::PAYMENT_REQUIRED,
                    json!({ "error": "Your pro plan doesn't include this format. Upgrade to unlock it.", "upgrade": true }),
                );
            }
            g.next += 1;
            let rid = format!("r{}", g.next);
            g.renders.insert(rid.clone(), (bodyv.clone(), 0));
            let p = g.projects.get_mut(*id).unwrap();
            let mut rs = p["renders"].as_array().cloned().unwrap_or_default();
            rs.insert(
                0,
                json!({ "id": rid, "status": "queued", "export": bodyv["export"] }),
            );
            p["renders"] = json!(rs);
            j(
                StatusCode::ACCEPTED,
                json!({ "id": rid, "status": "queued" }),
            )
        }
        ("GET", ["engine", "projects", id, "renders", rid]) => {
            let owned = g
                .projects
                .get(*id)
                .map(|p| {
                    p["renders"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|r| r["id"] == *rid)
                })
                .unwrap_or(false);
            if !owned {
                return err(StatusCode::NOT_FOUND, "Export not found.");
            }
            let e = g.renders.get_mut(*rid).unwrap();
            e.1 += 1;
            if e.1 < 2 {
                j(
                    StatusCode::OK,
                    json!({ "id": rid, "status": "running", "error": null, "report": null }),
                )
            } else {
                let res = e.0["export"]["resolution"].as_u64().unwrap_or(1080);
                let clamped: Vec<String> = if res > 1080 {
                    vec![format!("resolution {res} → 1080 (cloud export limit)")]
                } else {
                    vec![]
                };
                j(
                    StatusCode::OK,
                    json!({ "id": rid, "status": "done", "error": null, "report": { "width": 1080, "height": 1920, "fps": 30, "duration": 12.5, "clamped": clamped, "warnings": [] } }),
                )
            }
        }
        _ => err(
            StatusCode::NOT_FOUND,
            &format!("mock: no route {} {}", method, path),
        ),
    }
}
