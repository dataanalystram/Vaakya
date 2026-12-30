//! BYOK provider routing through the job API, against local mock providers.

#[path = "../../vaakya-providers/tests/mock/mod.rs"]
mod mock;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use mock::Mock;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use tower::ServiceExt;
use vaakya_asr::{Asr, FakeAsr};
use vaakya_core::Word;
use vaakya_server::{router, AppState, Config};

const TOKEN: &str = "test-token-0123456789";

fn cfg(dir: &Path) -> Config {
    Config {
        data_dir: dir.join("var"),
        media_root: dir.join("media"),
        token: TOKEN.into(),
        threads: 2,
        max_upload_bytes: 50 * 1024 * 1024,
        require_signed: false,
        fetch: Default::default(),
    }
}

fn fake(lang: &str, words: &[&str]) -> Arc<dyn Asr> {
    Arc::new(FakeAsr {
        language: lang.into(),
        words: words
            .iter()
            .enumerate()
            .map(|(i, w)| Word::new(w, 0.1 + i as f64 * 0.4, 0.4 + i as f64 * 0.4))
            .collect(),
    })
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let b = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {TOKEN}"));
    let req = match body {
        Some(v) => b
            .header("content-type", "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let st = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn media(app: &axum::Router, dir: &Path) -> String {
    let wav = dir.join("in.wav");
    let s: Vec<f32> = (0..32000).map(|i| (i as f32 * 0.07).sin() * 0.3).collect();
    vaakya_core::audio::write_wav(&wav, &s, 16000).unwrap();
    let req = Request::builder()
        .method("POST")
        .uri("/v1/media")
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("x-filename", "clip.wav")
        .body(Body::from(std::fs::read(&wav).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    v["media_path"].as_str().unwrap().to_string()
}

async fn run_job(app: &axum::Router, body: Value) -> Value {
    let (s, v) = call(app, "POST", "/v1/jobs", Some(body)).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    for _ in 0..300 {
        let (_, j) = call(app, "GET", &format!("/v1/jobs/{id}"), None).await;
        if j["status"] == "done" || j["status"] == "failed" {
            return j;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("job {id} did not finish");
}

fn groq_mock() -> Mock {
    Mock::start(|r| {
        assert_eq!(r.header("authorization"), Some("Bearer gsk_SECRETKEY"));
        mock::json(
            200,
            json!({"language":"hi","words":[{"word":"नमस्ते","start":0.1,"end":0.5},{"word":"दोस्तों","start":0.6,"end":1.0}]}),
        )
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn web_provider_field_runs_byok_and_never_stores_the_key() {
    let m = groq_mock();
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("hi", &["builtin"])).unwrap());
    let mp = media(&app, d.path()).await;
    // exactly what web/src/lib/transcribe.ts sends
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"both",
               "quota":{"caption_seconds":60},
               "provider":{"kind":"groq","base_url":format!("{}/openai/v1", m.base),"api_key":"gsk_SECRETKEY","model":null}}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert_eq!(r["asr_provider"], "groq");
    assert_eq!(r["byok"], true);
    assert_eq!(r["needs_alignment"], false);
    assert!(r["srt"].as_str().unwrap().contains("नमस्ते"));
    assert_eq!(r["usage"][0]["detail"]["byok"], true);
    assert_eq!(r["usage"][0]["detail"]["asr"], "groq");
    // key is not in the API response nor anywhere on disk
    assert!(!j.to_string().contains("SECRETKEY"));
    let mut found = false;
    for e in walk(&d.path().join("var")) {
        let b = std::fs::read(&e).unwrap();
        assert!(
            !String::from_utf8_lossy(&b).contains("SECRETKEY"),
            "key leaked into {e:?}"
        );
        found |= e.extension().is_some_and(|x| x == "json");
    }
    assert!(found, "job record was written");
}

fn walk(p: &Path) -> Vec<std::path::PathBuf> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir(p) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                v.extend(walk(&p));
            } else {
                v.push(p);
            }
        }
    }
    v
}

#[tokio::test(flavor = "multi_thread")]
async fn legacy_provider_failure_does_not_fall_back_to_pool() {
    let m = Mock::start(|_| mock::json(401, json!({"error":"invalid key"})));
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("hi", &["builtin"])).unwrap());
    let mp = media(&app, d.path()).await;
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi",
               "provider":{"kind":"deepgram","base_url":format!("{}/v1", m.base),"api_key":"bad","model":null}}),
    )
    .await;
    assert_eq!(j["status"], "failed");
    assert_eq!(j["error_code"], "asr_failed");
    assert!(j["error"].as_str().unwrap().contains("key rejected"), "{j}");
}

#[tokio::test(flavor = "multi_thread")]
async fn routing_profile_per_language_with_fallback_and_byok_roman() {
    // sarvam is down → built-in serves Tamil; Hindi Roman goes to an LLM key.
    let m = Mock::start(|r| match r.path.as_str() {
        "/sarvam/speech-to-text" => mock::json(503, json!({"error":"down"})),
        "/v1/chat/completions" => {
            let b = r.json();
            let lines: Vec<String> =
                serde_json::from_str(b["messages"][1]["content"].as_str().unwrap()).unwrap();
            let out: Vec<String> = lines
                .iter()
                .map(|l| {
                    l.split_whitespace()
                        .map(|_| "rom")
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            mock::json(
                200,
                json!({"choices":[{"message":{"content":serde_json::to_string(&out).unwrap()}}]}),
            )
        }
        _ => mock::json(404, json!({})),
    });
    let routing = json!({"rules":[
        {"language":"ta","task":"transcribe","chain":[{"type":"byok","provider":"sarvam"},{"type":"builtin","engine":"indic_conformer"}]},
        {"language":"hi","task":"transliterate_roman","chain":[{"type":"byok","provider":"openai"},{"type":"builtin","engine":"vaakya_translit"}]}
    ]});
    let providers = json!([
        {"kind":"sarvam","base_url":format!("{}/sarvam", m.base),"api_key":"sv"},
        {"kind":"openai","base_url":format!("{}/v1", m.base),"api_key":"sk-x"}
    ]);
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("ta", &["வணக்கம்"])).unwrap());
    let mp = media(&app, d.path()).await;
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"ta","routing":routing,"providers":providers}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert_eq!(r["asr_provider"], "builtin:indic_conformer");
    assert_eq!(r["byok"], false);
    assert!(r["warnings"].to_string().contains("sarvam"), "{r}");

    let app2 = router(
        AppState::start(cfg(&d.path().join("b")), fake("hi", &["क्या", "हाल", "है"])).unwrap(),
    );
    let mp = media(&app2, d.path()).await;
    let j = run_job(
        &app2,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"roman","routing":routing,"providers":providers}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert_eq!(r["roman_provider"], "openai");
    assert_eq!(r["roman_words"][0]["text"], "rom");
    assert!(r["srt"].as_str().unwrap().contains("क्या"));
}

#[tokio::test(flavor = "multi_thread")]
async fn opt_in_hindi_roman_accepts_direct_roman_engine() {
    // Built-in that writes Hinglish directly (Apex), opted in by a user rule
    // (the default Hindi Roman route is native ASR + transliterator, measured in
    // reports/ASR_INDIC_SUMMARY.md §2): no script-guard retry.
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("hi", &["kya", "haal", "hai"])).unwrap());
    let mp = media(&app, d.path()).await;
    // default profile: Apex is not used
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"roman","idempotency_key":"default"}),
    )
    .await;
    assert_ne!(j["result"]["asr_provider"], "builtin:apex", "{j}");
    assert_ne!(j["result"]["roman_provider"], "builtin:apex", "{j}");
    let routing = json!({"rules":[{"language":"hi","task":"transliterate_roman",
        "chain":[{"type":"builtin","engine":"apex"},{"type":"builtin","engine":"vaakya_translit"}]}]});
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"roman","routing":routing}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert_eq!(r["roman_provider"], "builtin:apex");
    assert_eq!(r["timings"]["script_retry"], false);
    assert_eq!(r["asr_provider"], "builtin:apex");
    // native script request on the same audio: guard still active
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"native","idempotency_key":"n"}),
    )
    .await;
    assert_eq!(j["result"]["timings"]["script_retry"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn resolve_and_text_endpoints() {
    let m = Mock::start(|_| {
        mock::json(
            200,
            json!({"choices":[{"message":{"content":"[\"Hello, there.\"]"}}]}),
        )
    });
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("en", &["x"])).unwrap());
    let routing = json!({"rules":[{"language":"world","task":"polish","chain":[{"type":"byok","provider":"groq"}]}]});
    let (s, v) = call(
        &app,
        "POST",
        "/v1/routing/resolve",
        Some(json!({"routing":routing,"providers":[{"kind":"groq","api_key":"k"}],"language":"en","task":"polish"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["matched"], "user:world");
    assert_eq!(v["chain"][0]["provider"], "groq");
    let (_, v) = call(
        &app,
        "POST",
        "/v1/routing/resolve",
        Some(json!({"language":"te","task":"transcribe"})),
    )
    .await;
    assert_eq!(v["chain"][0]["engine"], "indic_conformer");

    // polish without any key → clear error; with a key → lines
    let (s, v) = call(
        &app,
        "POST",
        "/v1/text",
        Some(json!({"task":"polish","lines":["hello there"],"source_lang":"en"})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(v["error_code"], "no_provider");
    let (s, v) = call(
        &app,
        "POST",
        "/v1/text",
        Some(json!({"task":"polish","lines":["hello there"],"source_lang":"en","routing":routing,
                    "providers":[{"kind":"groq","base_url":format!("{}/v1", m.base),"api_key":"k"}]})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["lines"][0], "Hello, there.");
    assert_eq!(v["by"], "groq");
    // transliterate with no keys → built-in
    let (s, v) = call(
        &app,
        "POST",
        "/v1/text",
        Some(json!({"task":"transliterate_roman","lines":["क्या कर रहे हो"],"source_lang":"hi"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["by"], "builtin:vaakya_translit");
    assert_eq!(v["lines"][0], "kya kar rahe ho");
}

#[tokio::test(flavor = "multi_thread")]
async fn hosted_key_missing_is_reported() {
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("hi", &["x"])).unwrap());
    let mp = media(&app, d.path()).await;
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi",
               "provider":{"kind":"groq","base_url":"http://127.0.0.1:9","api_key":""}}),
    )
    .await;
    assert_eq!(j["status"], "failed");
    assert!(
        j["error"].as_str().unwrap().contains("key not available"),
        "{j}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn web_shape_empty_routing_plus_own_key_uses_the_key_only() {
    // web/src/lib/transcribe.ts always sends `routing` (often empty) and the own key.
    let m = Mock::start(|_| mock::json(500, json!({"error":"down"})));
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake("hi", &["builtin"])).unwrap());
    let mp = media(&app, d.path()).await;
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","script":"roman","routing":{"version":1,"rules":[]},
               "provider":{"kind":"groq","base_url":format!("{}/v1", m.base),"api_key":"gsk_x","model":null}}),
    )
    .await;
    assert_eq!(
        j["status"], "failed",
        "own key failed → no silent pool fallback: {j}"
    );
    // a user rule that lists the built-in as fallback is honoured
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"hi","idempotency_key":"b",
               "routing":{"rules":[{"language":"hi","task":"transcribe","chain":[{"type":"byok","provider":"groq"},{"type":"builtin","engine":"indic_conformer"}]}]},
               "provider":{"kind":"groq","base_url":format!("{}/v1", m.base),"api_key":"gsk_x","model":null}}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    assert_eq!(j["result"]["byok"], false);
    assert_eq!(j["result"]["asr_provider"], "builtin:indic_conformer");
}

/// "Key stays on my device": the browser called ElevenLabs Scribe itself and sends only the reply.
#[tokio::test(flavor = "multi_thread")]
async fn device_transcript_skips_asr_and_builds_roman_captions() {
    let d = tempfile::tempdir().unwrap();
    // the built-in ASR must not be used: its words would show up in the captions
    let app = router(AppState::start(cfg(d.path()), fake("te", &["BUILTIN"])).unwrap());
    let mp = media(&app, d.path()).await;
    // shape of a real Scribe reply (words with spacing entries, ISO 639-3 language)
    let scribe = json!({"language_code":"tel","language_probability":0.98,"text":"నమస్తే అందరికీ మొబైల్",
        "words":[{"text":"నమస్తే","start":0.1,"end":0.5,"type":"word","logprob":-0.1},
                 {"text":" ","start":0.5,"end":0.6,"type":"spacing"},
                 {"text":"అందరికీ","start":0.6,"end":1.0,"type":"word"},
                 {"text":" ","start":1.0,"end":1.1,"type":"spacing"},
                 {"text":"మొబైల్","start":1.1,"end":1.6,"type":"word"}]});
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"te","script":"both",
               "quota":{"caption_seconds":60},"trim":{},
               "device_transcript":{"provider":"elevenlabs","raw":scribe}}),
    )
    .await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert_eq!(r["asr_provider"], "device:elevenlabs");
    assert_eq!(r["byok"], true);
    assert_eq!(r["transcript"]["language"], "te");
    assert_eq!(r["transcript"]["words"].as_array().unwrap().len(), 3);
    assert!(!j.to_string().contains("BUILTIN"));
    let roman = r["srt_roman"].as_str().unwrap().to_lowercase();
    assert!(roman.contains("mobile"), "{roman}");
    assert!(
        r["trim"].is_object(),
        "auto trim still runs on the uploaded media"
    );
    assert_eq!(r["usage"][0]["detail"]["byok"], true);

    // unsupported provider and empty replies fail clearly
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"te",
               "device_transcript":{"provider":"nope","raw":{}}}),
    )
    .await;
    assert_eq!(j["status"], "failed");
    assert_eq!(j["error_code"], "bad_device_transcript");
    let j = run_job(
        &app,
        json!({"account":"u1","media_path":mp,"language":"te",
               "device_transcript":{"provider":"elevenlabs","raw":{"words":[]}}}),
    )
    .await;
    assert_eq!(j["error_code"], "bad_device_transcript");
}
