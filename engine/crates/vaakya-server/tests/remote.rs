//! Remote media in (`media_url`) / outputs out (`upload_url`) against a local mock object store.
//! The mock listens on 127.0.0.1, so these tests run with `fetch.allow_private = true`
//! (the `VAAKYA_ALLOW_PRIVATE_FETCH=1` dev flag); the SSRF test runs with it off.

use axum::body::{Body, Bytes};
use axum::extract::{Path as AxPath, State};
use axum::http::{HeaderMap, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;
use vaakya_asr::{Asr, FakeAsr};
use vaakya_core::Word;
use vaakya_server::remote::{self, FetchConfig};
use vaakya_server::{router, AppState, Config};

const TOKEN: &str = "test-token-0123456789";

fn cfg(dir: &Path, allow_private: bool) -> Config {
    Config {
        data_dir: dir.join("var"),
        media_root: dir.join("media"),
        token: TOKEN.into(),
        threads: 2,
        max_upload_bytes: 50 * 1024 * 1024,
        require_signed: false,
        fetch: FetchConfig {
            allow_private,
            max_bytes: 20 * 1024 * 1024,
            timeout: std::time::Duration::from_secs(30),
        },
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

fn tone_wav(secs: f64) -> Vec<u8> {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("t.wav");
    let n = (secs * 16000.0) as usize;
    let s: Vec<f32> = (0..n).map(|i| (i as f32 * 0.07).sin() * 0.3).collect();
    vaakya_core::audio::write_wav(&p, &s, 16000).unwrap();
    std::fs::read(p).unwrap()
}

fn test_clip() -> Vec<u8> {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("c.mp4");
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
        .arg(&p)
        .output()
        .unwrap();
    assert!(o.status.success());
    std::fs::read(p).unwrap()
}

/// What the mock object store received on PUT: key → (content-type, body).
#[derive(Default)]
struct Mock {
    objects: Mutex<HashMap<String, (String, Vec<u8>)>>,
    files: HashMap<String, (String, Vec<u8>)>,
    hits: Mutex<Vec<String>>,
}

async fn mock_get(State(m): State<Arc<Mock>>, AxPath(name): AxPath<String>) -> Response {
    m.hits.lock().unwrap().push(name.clone());
    match name.as_str() {
        "expired.wav" => (
            StatusCode::FORBIDDEN,
            "<Error>SignatureDoesNotMatch</Error>",
        )
            .into_response(),
        "page.mp4" => ([("content-type", "text/html")], "<html>sign in</html>").into_response(),
        "moved.wav" => (StatusCode::FOUND, [("location", "/media/tone.wav")], "").into_response(),
        _ => match m.files.get(&name) {
            Some((ct, b)) => ([("content-type", ct.clone())], b.clone()).into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
    }
}

async fn mock_put(
    State(m): State<Arc<Mock>>,
    AxPath(key): AxPath<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if key.starts_with("denied/") {
        return (StatusCode::FORBIDDEN, "<Error>AccessDenied</Error>").into_response();
    }
    if headers.get("content-length").is_none() {
        return (StatusCode::LENGTH_REQUIRED, "R2 needs Content-Length").into_response();
    }
    let ct = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    m.objects.lock().unwrap().insert(key, (ct, body.to_vec()));
    ([("etag", "\"abc123\"")], "").into_response()
}

async fn start_mock(files: HashMap<String, (String, Vec<u8>)>) -> (String, Arc<Mock>) {
    let m = Arc::new(Mock {
        files,
        ..Default::default()
    });
    let app = axum::Router::new()
        .route("/media/{name}", get(mock_get))
        .route("/bucket/{*key}", put(mock_put))
        .with_state(m.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(l, app).await.unwrap();
    });
    (format!("http://{addr}"), m)
}

/// HMAC-signed JSON request (the only way remote URLs are accepted).
async fn signed(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let b = body.to_string();
    let ts = vaakya_server::jobs::now_unix();
    let sig = vaakya_server::sign::sign(TOKEN, ts, method, uri, b.as_bytes());
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-vaakya-ts", ts.to_string())
        .header("x-vaakya-sig", sig)
        .body(Body::from(b))
        .unwrap();
    send(app, req).await
}

async fn bearer(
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
    send(app, req).await
}

async fn send(app: &axum::Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let st = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

async fn wait(app: &axum::Router, path: &str) -> Value {
    for _ in 0..600 {
        let (_, j) = bearer(app, "GET", path, None).await;
        if j["status"] == "done" || j["status"] == "failed" {
            return j;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("{path} did not finish");
}

fn fetch_dir_empty(media_root: &Path) -> bool {
    std::fs::read_dir(remote::fetch_dir(media_root))
        .map(|mut d| d.next().is_none())
        .unwrap_or(true)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn job_fetches_media_url_uploads_captions_and_cleans_up() {
    let wav = tone_wav(2.0);
    let wav_len = wav.len() as u64;
    let mut files = HashMap::new();
    files.insert("tone.wav".to_string(), ("audio/wav".to_string(), wav));
    // R2 serves objects stored without a type as octet-stream
    files.insert(
        "noext".to_string(),
        ("application/octet-stream".to_string(), tone_wav(1.5)),
    );
    let (base, mock) = start_mock(files).await;
    let d = tempfile::tempdir().unwrap();
    let c = cfg(d.path(), true);
    let media_root = c.media_root.clone();
    let app = router(AppState::start(c, fake()).unwrap());

    let media_url = format!("{base}/media/tone.wav?X-Amz-Signature=supersecret");
    let req = json!({
        "account": "u1",
        "media_url": media_url,
        "media_max_bytes": 10_000_000,
        "language": "hi",
        "upload_url": format!("{base}/bucket/captions/p1/job.vtt?X-Amz-Signature=s2"),
        "upload_key": "captions/p1/job.vtt",
        "upload_format": "vtt",
        "idempotency_key": "remote-1"
    });

    // bearer auth is not enough for remote URLs
    let (st, v) = bearer(&app, "POST", "/v1/jobs", Some(req.clone())).await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{v}");

    let (st, v) = signed(&app, "POST", "/v1/jobs", req.clone()).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    let j = wait(&app, &format!("/v1/jobs/{id}")).await;
    assert_eq!(j["status"], "done", "{j}");
    assert!(j["error_code"].is_null(), "{j}");
    assert_eq!(j["media_bytes"], wav_len);
    assert_eq!(j["upload"]["key"], "captions/p1/job.vtt");
    assert_eq!(j["upload"]["etag"], "\"abc123\"");
    assert!(j["result"]["transcript"]["words"].as_array().unwrap().len() == 4);
    {
        let objs = mock.objects.lock().unwrap();
        let (ct, body) = objs.get("captions/p1/job.vtt").expect("captions PUT");
        assert!(ct.starts_with("text/vtt"), "{ct}");
        assert!(String::from_utf8_lossy(body).starts_with("WEBVTT"));
        assert_eq!(j["upload"]["bytes"], body.len() as u64);
    }
    assert!(fetch_dir_empty(&media_root), "temp media must be deleted");

    // same idempotency key → same job, no second download
    let (st, v) = signed(&app, "POST", "/v1/jobs", req).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["id"], id.as_str());
    assert_eq!(mock.hits.lock().unwrap().len(), 1);

    // octet-stream without extension + redirect hop + default srt upload with no key
    for (name, key) in [("noext", "a/one.srt"), ("moved.wav", "a/two.srt")] {
        let (st, v) = signed(
            &app,
            "POST",
            "/v1/jobs",
            json!({"account": "u1", "media_url": format!("{base}/media/{name}"),
                   "upload_url": format!("{base}/bucket/{key}")}),
        )
        .await;
        assert_eq!(st, StatusCode::ACCEPTED, "{v}");
        let j = wait(&app, &format!("/v1/jobs/{}", v["id"].as_str().unwrap())).await;
        assert_eq!(j["status"], "done", "{name}: {j}");
        assert_eq!(
            j["upload"]["key"],
            format!("bucket/{key}"),
            "key defaults to URL path"
        );
        let objs = mock.objects.lock().unwrap();
        let (ct, body) = objs.get(key).unwrap();
        assert_eq!(ct, "application/x-subrip");
        assert!(String::from_utf8_lossy(body).contains("-->"));
    }
    assert!(fetch_dir_empty(&media_root));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fetch_failures_are_coded_and_leave_no_temp_files() {
    let mut files = HashMap::new();
    files.insert(
        "tone.wav".to_string(),
        ("audio/wav".to_string(), tone_wav(1.0)),
    );
    let (base, _mock) = start_mock(files).await;
    let d = tempfile::tempdir().unwrap();
    let c = cfg(d.path(), true);
    let media_root = c.media_root.clone();
    let app = router(AppState::start(c, fake()).unwrap());

    let cases = [
        (
            json!({"media_url": format!("{base}/media/page.mp4")}),
            "media_bad_type",
        ),
        (
            json!({"media_url": format!("{base}/media/expired.wav?X-Amz-Signature=topsecret")}),
            "media_fetch_failed",
        ),
        (
            json!({"media_url": format!("{base}/media/missing.wav")}),
            "media_fetch_failed",
        ),
        (
            json!({"media_url": format!("{base}/media/tone.wav"), "media_max_bytes": 1000}),
            "media_too_large",
        ),
    ];
    for (mut body, code) in cases {
        body["account"] = json!("u1");
        let (st, v) = signed(&app, "POST", "/v1/jobs", body.clone()).await;
        assert_eq!(st, StatusCode::ACCEPTED, "{v}");
        let j = wait(&app, &format!("/v1/jobs/{}", v["id"].as_str().unwrap())).await;
        assert_eq!(j["status"], "failed", "{body}: {j}");
        assert_eq!(j["error_code"], code, "{body}: {j}");
        let e = j["error"].as_str().unwrap();
        assert!(!e.contains("topsecret"), "presigned signature leaked: {e}");
    }
    assert!(fetch_dir_empty(&media_root));

    // upload refused by the store: transcript kept, job done with error_code upload_failed
    let (_, v) = signed(
        &app,
        "POST",
        "/v1/jobs",
        json!({"account": "u1", "media_url": format!("{base}/media/tone.wav"),
               "upload_url": format!("{base}/bucket/denied/x.srt?X-Amz-Signature=zzz")}),
    )
    .await;
    let j = wait(&app, &format!("/v1/jobs/{}", v["id"].as_str().unwrap())).await;
    assert_eq!(j["status"], "done", "{j}");
    assert_eq!(j["error_code"], "upload_failed");
    assert!(j["error"].as_str().unwrap().contains("403"));
    assert!(!j["error"].as_str().unwrap().contains("zzz"));
    assert!(j["result"]["srt"].as_str().unwrap().contains("-->"));
    assert!(j["upload"].is_null());

    // up-front validation
    let (st, _) = signed(
        &app,
        "POST",
        "/v1/jobs",
        json!({"account": "u", "media_url": "ftp://x/y.wav"}),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = signed(&app, "POST", "/v1/jobs", json!({"account": "u", "media_url": format!("{base}/media/tone.wav"), "media_path": "a.wav"})).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn private_targets_refused_without_dev_flag() {
    let d = tempfile::tempdir().unwrap();
    let c = cfg(d.path(), false);
    let fc = c.fetch.clone();
    let media_root = c.media_root.clone();
    let app = router(AppState::start(c, fake()).unwrap());
    for (url, code) in [
        ("http://127.0.0.1:9/a.wav", "media_url_invalid"), // plain http
        ("https://127.0.0.1/a.wav", "media_url_blocked"),
        (
            "https://169.254.169.254/latest/meta-data/",
            "media_url_blocked",
        ),
        ("https://[::1]/a.wav", "media_url_blocked"),
        ("https://10.0.0.5/a.wav", "media_url_blocked"),
        ("https://localhost/a.wav", "media_url_blocked"),
    ] {
        let (st, v) = signed(
            &app,
            "POST",
            "/v1/jobs",
            json!({"account": "u", "media_url": url}),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{url}: {v}");
        assert_eq!(v["code"], code, "{url}: {v}");
        let (st, v) = signed(&app, "POST", "/v1/renders", json!({"account": "u", "media_url": url, "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false}})).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "render {url}: {v}");
        let (st, v) = signed(
            &app,
            "POST",
            "/v1/jobs",
            json!({"account": "u", "media_path": "x.wav", "upload_url": url}),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "upload {url}: {v}");
    }
    // A host *name* that resolves to a private address is caught at connect time by the
    // guarding resolver (DNS-rebinding safe). The container's own hostname resolves to its
    // private interface address in most sandboxes; skip when it does not.
    let host = std::fs::read_to_string("/etc/hostname")
        .unwrap_or_default()
        .trim()
        .to_string();
    let resolves_private = !host.is_empty()
        && std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), 443))
            .map(|mut a| a.any(|a| !remote::ip_is_public(a.ip())))
            .unwrap_or(false);
    if resolves_private {
        let e = remote::fetch(
            &format!("https://{host}/x.wav"),
            &remote::fetch_dir(&media_root),
            "t",
            1000,
            &fc,
        )
        .unwrap_err();
        assert_eq!(e.code, "media_url_blocked", "{e:?}");
    } else {
        eprintln!(
            "skipped resolver check: hostname '{host}' does not resolve to a private address"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn probe_and_timeline_render_from_urls_with_upload() {
    let clip = test_clip();
    let mut files = HashMap::new();
    files.insert("clip.mp4".to_string(), ("video/mp4".to_string(), clip));
    let (base, mock) = start_mock(files).await;
    let d = tempfile::tempdir().unwrap();
    let c = cfg(d.path(), true);
    let media_root = c.media_root.clone();
    let app = router(AppState::start(c, fake()).unwrap());

    let (st, v) = bearer(
        &app,
        "POST",
        "/v1/probe",
        Some(json!({"media_url": format!("{base}/media/clip.mp4")})),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN, "{v}");
    let (st, v) = signed(
        &app,
        "POST",
        "/v1/probe",
        json!({"media_url": format!("{base}/media/clip.mp4")}),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["width"], 320);
    let (st, v) = signed(
        &app,
        "POST",
        "/v1/probe",
        json!({"media_url": format!("{base}/media/page.mp4")}),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["code"], "media_bad_type");
    assert!(fetch_dir_empty(&media_root));

    let body = json!({
        "account": "u1",
        "timeline": {"aspect": "1:1", "tracks": [
            {"kind": "video", "clips": [{"src": "r2:clip", "in": 0.1, "out": 1.4}]},
            {"kind": "text", "clips": [{"start": 0, "end": 1, "text": {"text": "Hi"}}]}
        ]},
        "timeline_media": {"r2:clip": format!("{base}/media/clip.mp4?X-Amz-Signature=q")},
        "media_max_bytes": 5_000_000,
        "export": {"container": "webm", "codec": "vp9", "resolution": 240, "fps": 24, "quality": "draft"},
        "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false},
        "upload_url": format!("{base}/bucket/renders/p1/out.webm?X-Amz-Signature=w"),
        "upload_key": "renders/p1/out.webm"
    });
    let (st, v) = signed(&app, "POST", "/v1/timeline/renders", body).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    let j = wait(&app, &format!("/v1/renders/{}", v["id"].as_str().unwrap())).await;
    assert_eq!(j["status"], "done", "{j}");
    assert_eq!(j["upload"]["key"], "renders/p1/out.webm");
    assert_eq!(j["upload"]["content_type"], "video/webm");
    assert!(j["media_bytes"].as_u64().unwrap() > 1000);
    {
        let objs = mock.objects.lock().unwrap();
        let (ct, b) = objs.get("renders/p1/out.webm").unwrap();
        assert_eq!(ct, "video/webm");
        assert!(b.len() > 500);
        assert_eq!(j["upload"]["bytes"], b.len() as u64);
    }
    assert!(fetch_dir_empty(&media_root));

    // single-media burn-in render from media_url
    let (st, v) = signed(&app, "POST", "/v1/renders", json!({
        "account": "u1",
        "media_url": format!("{base}/media/clip.mp4"),
        "words": [{"text": "hello", "start": 0.1, "end": 0.6}, {"text": "world", "start": 0.7, "end": 1.2}],
        "preset": vaakya_render::presets::all()[0].id,
        "resolution": 240, "fps": 24,
        "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false},
        "upload_url": format!("{base}/bucket/renders/p1/burn.mp4"),
        "upload_key": "renders/p1/burn.mp4"
    })).await;
    assert_eq!(st, StatusCode::ACCEPTED, "{v}");
    let j = wait(&app, &format!("/v1/renders/{}", v["id"].as_str().unwrap())).await;
    assert_eq!(j["status"], "done", "{j}");
    assert_eq!(j["upload"]["content_type"], "video/mp4");
    assert!(mock
        .objects
        .lock()
        .unwrap()
        .contains_key("renders/p1/burn.mp4"));
    assert!(fetch_dir_empty(&media_root));
}
