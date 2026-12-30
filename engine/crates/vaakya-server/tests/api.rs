use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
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

fn fake() -> Arc<dyn Asr> {
    Arc::new(FakeAsr {
        language: "hi".into(),
        words: vec![
            Word::new("क्या", 0.1, 0.4),
            Word::new("कर", 0.45, 0.7),
            Word::new("रहे", 0.75, 1.0),
            Word::new("हो", 1.05, 1.3),
        ],
    })
}

fn tone_wav(path: &Path, secs: f64) {
    let n = (secs * 16000.0) as usize;
    let s: Vec<f32> = (0..n).map(|i| (i as f32 * 0.07).sin() * 0.3).collect();
    vaakya_core::audio::write_wav(path, &s, 16000).unwrap();
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    auth: bool,
) -> (StatusCode, Value) {
    let mut b = Request::builder().method(method).uri(uri);
    if auth {
        b = b.header("authorization", format!("Bearer {TOKEN}"));
    }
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

async fn upload(app: &axum::Router, file: &Path) -> String {
    let req = Request::builder()
        .method("POST")
        .uri("/v1/media")
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("x-filename", "clip.wav")
        .body(Body::from(std::fs::read(file).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    v["media_path"].as_str().unwrap().to_string()
}

async fn wait(app: &axum::Router, id: &str, secs: u64) -> Value {
    for _ in 0..(secs * 10) {
        let (_, j) = call(app, "GET", &format!("/v1/jobs/{id}"), None, true).await;
        if j["status"] == "done" || j["status"] == "failed" {
            return j;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("job {id} did not finish");
}

#[tokio::test]
async fn health_is_public_and_v1_needs_token() {
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake()).unwrap());
    let (s, v) = call(&app, "GET", "/health", None, false).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["product"], "Vaakya");
    let (s, _) = call(
        &app,
        "POST",
        "/v1/romanize",
        Some(json!({"text":"x","lang":"hi"})),
        false,
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stateless_endpoints() {
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake()).unwrap());
    let (s, v) = call(
        &app,
        "POST",
        "/v1/romanize",
        Some(json!({"text":"क्या कर रहे हो","lang":"hi"})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["text"], "kya kar rahe ho");
    let words = json!([{"text":"um","start":0.0,"end":0.3},{"text":"hello","start":2.0,"end":2.4}]);
    let (s, plan) = call(
        &app,
        "POST",
        "/v1/trim/plan",
        Some(json!({"words":words,"duration":2.5})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let n = plan["cuts"].as_array().unwrap().len();
    assert!(n >= 2, "{plan}");
    let (s, t) = call(
        &app,
        "POST",
        "/v1/trim/toggle",
        Some(json!({"plan":plan,"id":1,"active":false})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(t["plan"]["cuts"][0]["active"], false);
    let (s, e) = call(
        &app,
        "POST",
        "/v1/export",
        Some(json!({"words":words,"format":"srt"})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(e["content"].as_str().unwrap().contains("-->"));
    let (s, _) = call(
        &app,
        "POST",
        "/v1/export",
        Some(json!({"words":words,"format":"docx"})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn job_lifecycle_metering_and_idempotency() {
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake()).unwrap());
    let wav = d.path().join("in.wav");
    tone_wav(&wav, 2.4);
    let media = upload(&app, &wav).await;
    let body = json!({"account":"acct-1","media_path":media,"language":"hi","script":"both",
                      "trim":{}, "quota":{"caption_seconds":120,"trim_seconds":60},"idempotency_key":"k1"});
    let (s, v) = call(&app, "POST", "/v1/jobs", Some(body.clone()), true).await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let id = v["id"].as_str().unwrap().to_string();
    let (s2, v2) = call(&app, "POST", "/v1/jobs", Some(body), true).await;
    assert_eq!(s2, StatusCode::OK);
    assert_eq!(v2["id"], id.as_str());
    let j = wait(&app, &id, 20).await;
    assert_eq!(j["status"], "done", "{j}");
    let r = &j["result"];
    assert!(r["srt"].as_str().unwrap().contains("क्या"));
    assert!(r["srt_roman"].as_str().unwrap().contains("kya kar rahe ho"));
    assert!(r["trim"]["cuts"].is_array());
    let (_, usage) = call(&app, "GET", "/v1/usage?account=acct-1", None, true).await;
    let meters: Vec<&str> = usage
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["meter"].as_str().unwrap())
        .collect();
    assert_eq!(meters.len(), 3, "{usage}");
    assert!(
        meters.contains(&"caption_seconds")
            && meters.contains(&"trim_seconds")
            && meters.contains(&"translit_seconds")
    );
    assert_eq!(usage[0]["billed_seconds"], 3);
}

#[tokio::test]
async fn quota_and_path_safety() {
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), fake()).unwrap());
    let wav = d.path().join("in.wav");
    tone_wav(&wav, 5.0);
    let media = upload(&app, &wav).await;
    let (_, v) = call(
        &app,
        "POST",
        "/v1/jobs",
        Some(json!({"account":"a","media_path":media,"quota":{"caption_seconds":2}})),
        true,
    )
    .await;
    let j = wait(&app, v["id"].as_str().unwrap(), 20).await;
    assert_eq!(j["status"], "failed");
    assert_eq!(j["error_code"], "insufficient_quota");
    let (s, _) = call(
        &app,
        "POST",
        "/v1/jobs",
        Some(json!({"account":"a","media_path":"../../etc/passwd"})),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn crash_recovery_requeues_running_jobs() {
    let d = tempfile::tempdir().unwrap();
    let c = cfg(d.path());
    std::fs::create_dir_all(c.media_root.join("uploads")).unwrap();
    tone_wav(&c.media_root.join("uploads/x.wav"), 1.5);
    std::fs::create_dir_all(c.data_dir.join("jobs")).unwrap();
    // a job that was "running" when the process died
    let job = json!({"id":"job-crashed","status":"running","request":{"account":"a","media_path":"uploads/x.wav"},
                     "result":null,"error":null,"error_code":null,"attempts":1,"created_unix":1,"updated_unix":1});
    std::fs::write(c.data_dir.join("jobs/job-crashed.json"), job.to_string()).unwrap();
    std::fs::write(c.data_dir.join("jobs/torn.json"), "{\"id\":").unwrap(); // torn file is ignored
    let app = router(AppState::start(c, fake()).unwrap());
    let j = wait(&app, "job-crashed", 20).await;
    assert_eq!(j["status"], "done");
    assert_eq!(j["attempts"], 2);
}

fn model_path() -> PathBuf {
    std::env::var("VAAKYA_TEST_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../models/ggml-tiny.bin")
        })
}

#[tokio::test]
async fn real_whisper_tiny_end_to_end() {
    let m = model_path();
    let clip = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data/speech/espeak_en.wav");
    if !m.exists() || !clip.exists() {
        eprintln!("SKIPPED: model or clip missing ({m:?})");
        return;
    }
    let asr: Arc<dyn Asr> = Arc::new(vaakya_asr::WhisperAsr::load(&m).unwrap());
    let d = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(d.path()), asr).unwrap());
    let media = upload(&app, &clip).await;
    let (_, v) = call(
        &app,
        "POST",
        "/v1/jobs",
        Some(json!({"account":"a","media_path":media,"language":"en"})),
        true,
    )
    .await;
    let j = wait(&app, v["id"].as_str().unwrap(), 120).await;
    assert_eq!(j["status"], "done", "{j}");
    let words = j["result"]["transcript"]["words"].as_array().unwrap();
    assert!(words.len() >= 10);
    let text: String = words
        .iter()
        .map(|w| w["text"].as_str().unwrap().to_lowercase())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("talk about"), "{text}");
    // word timings are monotonic and inside the clip
    let mut last = 0.0;
    for w in words {
        let s = w["start"].as_f64().unwrap();
        assert!(s + 1e-6 >= last && w["end"].as_f64().unwrap() <= 7.0);
        last = s;
    }
}

async fn raw(app: &axum::Router, req: Request<Body>) -> (StatusCode, Vec<u8>, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let st = res.status();
    let ct = res
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (st, bytes, ct)
}

#[tokio::test]
async fn signed_requests_accepted_and_tampering_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = cfg(dir.path());
    c.require_signed = true;
    let app = router(AppState::start(c, fake()).unwrap());
    let body = json!({"text": "क्या", "lang": "hi"}).to_string();
    let ts = vaakya_server::jobs::now_unix();
    let sig = vaakya_server::sign::sign(TOKEN, ts, "POST", "/v1/romanize", body.as_bytes());
    let mk = |b: &str, sig: &str, ts: u64| {
        Request::builder()
            .method("POST")
            .uri("/v1/romanize")
            .header("content-type", "application/json")
            .header("x-vaakya-ts", ts.to_string())
            .header("x-vaakya-sig", sig)
            .body(Body::from(b.to_string()))
            .unwrap()
    };
    let (st, b, _) = raw(&app, mk(&body, &sig, ts)).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    // tampered body, stale timestamp, plain bearer in signed-only mode → 401
    let (st, _, _) = raw(&app, mk(&body.replace("क्या", "हो"), &sig, ts)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let old = ts - 3600;
    let sig_old = vaakya_server::sign::sign(TOKEN, old, "POST", "/v1/romanize", body.as_bytes());
    let (st, _, _) = raw(&app, mk(&body, &sig_old, old)).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = call(
        &app,
        "POST",
        "/v1/romanize",
        Some(json!({"text": "a", "lang": "hi"})),
        true,
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn styles_fonts_preview_and_render_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let app = router(AppState::start(cfg(dir.path()), fake()).unwrap());
    let (st, v) = call(&app, "GET", "/v1/styles", None, true).await;
    assert_eq!(st, StatusCode::OK);
    assert!(v["count"].as_u64().unwrap() >= 60, "{v}");
    let first = v["styles"][0]["id"].as_str().unwrap().to_string();
    let (st, v) = call(&app, "GET", "/v1/styles?q=zzzz-no-such-style", None, true).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["count"], 0);

    let thumb = Request::builder()
        .uri(format!("/v1/styles/{first}.png"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .body(Body::empty())
        .unwrap();
    let (st, b, ct) = raw(&app, thumb).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ct, "image/png");
    assert_eq!(&b[1..4], b"PNG");

    let (st, v) = call(&app, "GET", "/v1/fonts?script=Devanagari", None, true).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["count"].as_u64().unwrap() >= 3);
    let (_, v2) = call(&app, "GET", "/v1/fonts?q=noto", None, true).await;
    assert!(v2["count"].as_u64().unwrap() >= 1);

    let prev = Request::builder()
        .method("POST")
        .uri("/v1/preview")
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({"preset": first, "t": 0.6, "width": 180, "height": 320}).to_string(),
        ))
        .unwrap();
    let (st, b, ct) = raw(&app, prev).await;
    assert_eq!(st, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    assert_eq!(ct, "image/png");

    let (st, v) = call(
        &app,
        "POST",
        "/v1/preview",
        Some(json!({"preset": "no-such"})),
        true,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");

    // captions-only alpha WebM from words (no media), crash-safe job record, idempotent
    let req = json!({
        "account": "u1",
        "words": [{"text": "नमस्ते", "start": 0.1, "end": 0.6}, {"text": "dosto", "start": 0.7, "end": 1.2}],
        "preset": first,
        "aspect": "9:16",
        "resolution": 720,
        "fps": 24,
        "output": {"kind": "alpha-webm"},
        "duration": 1.5,
        "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false},
        "idempotency_key": "render-test-1"
    });
    let (st, v) = call(&app, "POST", "/v1/renders", Some(req.clone()), true).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let (_, again) = call(&app, "POST", "/v1/renders", Some(req), true).await;
    assert_eq!(again["id"], id.as_str());
    let mut job = Value::Null;
    for _ in 0..240 {
        let (_, j) = call(&app, "GET", &format!("/v1/renders/{id}"), None, true).await;
        if j["status"] == "done" || j["status"] == "failed" {
            job = j;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert_eq!(job["status"], "done", "{job}");
    assert!(dir.path().join("var").exists());
    let file = Request::builder()
        .uri(format!("/v1/renders/{id}/file"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .body(Body::empty())
        .unwrap();
    let (st, b, ct) = raw(&app, file).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ct, "video/webm");
    assert!(b.len() > 1000);
    let (st, _) = call(&app, "POST", "/v1/renders", Some(json!({"account": "u", "words": [], "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false}})), true).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn probe_timeline_render_and_txt_export() {
    let dir = tempfile::tempdir().unwrap();
    let c = cfg(dir.path());
    std::fs::create_dir_all(&c.media_root).unwrap();
    let clip = c.media_root.join("clip.mp4");
    let o = std::process::Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc=s=320x240:r=30:d=1.5",
            "-f",
            "lavfi",
            "-i",
            "sine=f=440:d=1.5",
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-shortest",
        ])
        .arg(&clip)
        .output()
        .unwrap();
    assert!(o.status.success());
    std::fs::write(c.media_root.join("junk.mp4"), vec![7u8; 5000]).unwrap();
    let app = router(AppState::start(c, fake()).unwrap());

    let (st, v) = call(
        &app,
        "POST",
        "/v1/probe",
        Some(json!({"media_path": "clip.mp4"})),
        true,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["has_video"], true);
    assert_eq!(v["width"], 320);
    let (st, v) = call(
        &app,
        "POST",
        "/v1/probe",
        Some(json!({"media_path": "junk.mp4"})),
        true,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["error"].as_str().unwrap().contains("unsupported"));
    let (st, _) = call(
        &app,
        "POST",
        "/v1/probe",
        Some(json!({"media_path": "../../etc/passwd"})),
        true,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let body = json!({
        "account": "u1",
        "timeline": {"aspect": "1:1", "tracks": [
            {"kind": "video", "clips": [{"src": "clip.mp4", "in": 0.1, "out": 1.4, "filter": "mono"}]},
            {"kind": "text", "clips": [{"start": 0, "end": 1, "text": {"text": "Hi"}}]}
        ]},
        "export": {"container": "webm", "codec": "vp9", "resolution": 240, "fps": 24, "quality": "draft"},
        "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false}
    });
    let (st, v) = call(&app, "POST", "/v1/timeline/renders", Some(body), true).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let mut job = Value::Null;
    for _ in 0..240 {
        let (_, j) = call(&app, "GET", &format!("/v1/renders/{id}"), None, true).await;
        if j["status"] == "done" || j["status"] == "failed" {
            job = j;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert_eq!(job["status"], "done", "{job}");
    assert_eq!(job["timeline_report"]["width"], 240);
    let file = Request::builder()
        .uri(format!("/v1/renders/{id}/file"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .body(Body::empty())
        .unwrap();
    let (st, b, ct) = raw(&app, file).await;
    assert_eq!((st, ct.as_str()), (StatusCode::OK, "video/webm"));
    assert!(b.len() > 500);

    // timeline with a path outside the media root is refused up front
    let (st, _) = call(&app, "POST", "/v1/timeline/renders", Some(json!({"account": "u", "timeline": {"tracks": [{"kind": "video", "clips": [{"src": "../x.mp4"}]}]}, "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false}})), true).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let (st, v) = call(&app, "POST", "/v1/export", Some(json!({"words": [{"text": "hello", "start": 0.0, "end": 0.4}, {"text": "world.", "start": 0.5, "end": 0.9}], "format": "txt"})), true).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["content"], "hello world.\n");
}
