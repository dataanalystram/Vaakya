//! Adapter tests against local mock HTTP servers only (no real API calls).

mod mock;

use mock::{bytes, json, pcm, Mock};
use serde_json::json as j;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use vaakya_asr::{Asr, AsrOptions, FakeAsr};
use vaakya_core::Word;
use vaakya_providers::assemblyai::AssemblyAiAsr;
use vaakya_providers::chain::FallbackAsr;
use vaakya_providers::routing::{BuiltinEngine, RoutingProfile, Target, Task};
use vaakya_providers::*;

fn opts(lang: Option<&str>) -> AsrOptions {
    AsrOptions {
        language: lang.map(str::to_string),
        ..Default::default()
    }
}

fn spec(kind: &str, base: &str, key: &str) -> ProviderSpec {
    ProviderSpec::new(kind, base, key)
}

#[test]
fn groq_openai_compatible_word_timestamps() {
    let m = Mock::start(|_| {
        json(
            200,
            j!({"language":"hindi","text":"नमस्ते दोस्तों","words":[
                {"word":"नमस्ते","start":0.1,"end":0.6},{"word":"दोस्तों","start":0.7,"end":1.2}]}),
        )
    });
    let a = build_asr(&spec("groq", &format!("{}/openai/v1", m.base), "gsk_test")).unwrap();
    let t = a.transcribe_detailed(&pcm(2.0), &opts(Some("hi"))).unwrap();
    assert!(!t.needs_alignment);
    assert_eq!(t.transcript.language, "hi");
    assert_eq!(t.transcript.words.len(), 2);
    assert_eq!(t.transcript.words[1].text, "दोस्तों");
    let r = &m.requests()[0];
    assert_eq!(r.method, "POST");
    assert_eq!(r.path, "/openai/v1/audio/transcriptions");
    assert_eq!(r.header("authorization"), Some("Bearer gsk_test"));
    assert!(r
        .header("content-type")
        .unwrap()
        .starts_with("multipart/form-data"));
    assert_eq!(r.form("model").as_deref(), Some("whisper-large-v3-turbo"));
    assert_eq!(r.form("response_format").as_deref(), Some("verbose_json"));
    assert_eq!(
        r.form_all("timestamp_granularities[]"),
        vec!["word", "segment"]
    );
    assert_eq!(r.form("language").as_deref(), Some("hi"));
    assert!(r.body.windows(4).any(|w| w == b"RIFF"), "WAV uploaded");
    // Asr trait object works too
    assert_eq!(a.name(), "groq");
}

#[test]
fn ollama_segments_only_needs_alignment_and_no_auth_header() {
    let m = Mock::start(|_| {
        json(
            200,
            j!({"text":"hello there world","segments":[{"text":"hello there","start":0.0,"end":1.0},{"text":"world","start":1.0,"end":1.5}]}),
        )
    });
    let a = build_asr(&spec("ollama", &m.base, "")).unwrap();
    let t = a.transcribe_detailed(&pcm(1.5), &opts(Some("en"))).unwrap();
    assert!(t.needs_alignment);
    assert_eq!(t.transcript.text(), "hello there world");
    assert_eq!(t.transcript.words[2].start, 1.0);
    assert!(a.last_needs_alignment());
    let r = &m.requests()[0];
    assert_eq!(r.path, "/v1/audio/transcriptions");
    assert!(r.header("authorization").is_none());
}

#[test]
fn openai_translate_and_whisper_cpp_server() {
    let m = Mock::start(|r| {
        if r.path == "/inference" {
            json(
                200,
                j!({"language":"ta","segments":[{"text":"வணக்கம்","start":0.0,"end":0.8,
                    "words":[{"word":"வணக்கம்","start":0.05,"end":0.75,"probability":0.9}]}]}),
            )
        } else {
            json(200, j!({"text":"hello friends"}))
        }
    });
    let mut o = opts(Some("hi"));
    o.translate = true;
    let a = build_asr(&spec("openai", &format!("{}/v1", m.base), "sk-x")).unwrap();
    let t = a.transcribe_detailed(&pcm(1.0), &o).unwrap();
    assert_eq!(t.transcript.language, "en");
    assert!(t.needs_alignment);
    assert_eq!(m.requests()[0].path, "/v1/audio/translations");
    assert!(m.requests()[0].form("timestamp_granularities[]").is_none());

    let w = build_asr(&spec("whispercpp", &m.base, "")).unwrap();
    let t = w.transcribe_detailed(&pcm(1.0), &opts(Some("ta"))).unwrap();
    assert!(!t.needs_alignment);
    assert_eq!(t.transcript.words[0].start, 0.05);
    assert!((t.transcript.words[0].prob - 0.9).abs() < 1e-6);
    assert_eq!(m.requests()[1].form("language").as_deref(), Some("ta"));
}

#[test]
fn deepgram_listen() {
    let m = Mock::start(|_| {
        json(
            200,
            j!({"results":{"channels":[{"detected_language":"ta","alternatives":[{"transcript":"x",
                "words":[{"word":"vanakkam","punctuated_word":"Vanakkam,","start":0.2,"end":0.9,"confidence":0.8}]}]}]}}),
        )
    });
    let a = build_asr(&spec("deepgram", &format!("{}/v1", m.base), "dgkey")).unwrap();
    let t = a.transcribe_detailed(&pcm(1.0), &opts(None)).unwrap();
    assert_eq!(t.transcript.words[0].text, "Vanakkam,");
    assert_eq!(t.transcript.language, "ta");
    let r = &m.requests()[0];
    assert!(r.path.starts_with("/v1/listen?model=nova-3"));
    assert!(r.path.contains("detect_language=true"));
    assert_eq!(r.header("authorization"), Some("Token dgkey"));
    assert_eq!(r.header("content-type"), Some("audio/wav"));
    a.transcribe_detailed(&pcm(1.0), &opts(Some("hi-IN")))
        .unwrap();
    assert!(m.requests()[1].path.contains("&language=hi"));
}

#[test]
fn assemblyai_upload_create_poll() {
    let polls = Arc::new(AtomicUsize::new(0));
    let p2 = polls.clone();
    let m = Mock::start(move |r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/v2/upload") => json(200, j!({"upload_url":"https://cdn.example/a"})),
        ("POST", "/v2/transcript") => json(200, j!({"id":"t1","status":"queued"})),
        ("GET", "/v2/transcript/t1") => {
            if p2.fetch_add(1, Ordering::SeqCst) == 0 {
                json(200, j!({"id":"t1","status":"processing"}))
            } else {
                json(
                    200,
                    j!({"id":"t1","status":"completed","language_code":"hi","text":"a b",
                        "words":[{"text":"a","start":100,"end":400,"confidence":0.7},{"text":"b","start":500,"end":900}]}),
                )
            }
        }
        _ => json(404, j!({})),
    });
    let a = AssemblyAiAsr::new(spec("assemblyai", &format!("{}/v2", m.base), "aai"))
        .with_poll(Duration::from_millis(5));
    let t = vaakya_providers::ProviderAsr::transcribe_detailed(&a, &pcm(1.0), &opts(None)).unwrap();
    assert_eq!(t.transcript.words[0].start, 0.1);
    assert_eq!(t.transcript.words[1].end, 0.9);
    assert_eq!(t.transcript.language, "hi");
    let reqs = m.requests();
    assert_eq!(reqs[0].header("authorization"), Some("aai"));
    let body = reqs[1].json();
    assert_eq!(body["audio_url"], "https://cdn.example/a");
    assert_eq!(body["language_detection"], true);
    assert_eq!(polls.load(Ordering::SeqCst), 2);
}

#[test]
fn assemblyai_error_status() {
    let m = Mock::start(|r| match r.path.as_str() {
        "/v2/upload" => json(200, j!({"upload_url":"u"})),
        "/v2/transcript" => json(200, j!({"id":"t2"})),
        _ => json(200, j!({"status":"error","error":"audio too short"})),
    });
    let a = AssemblyAiAsr::new(spec("assemblyai", &format!("{}/v2", m.base), "k"))
        .with_poll(Duration::from_millis(5));
    let e = vaakya_providers::ProviderAsr::transcribe_detailed(&a, &pcm(0.5), &opts(Some("en")))
        .unwrap_err();
    assert_eq!(e.code(), "provider_job_failed");
    assert!(e.to_string().contains("audio too short"));
}

#[test]
fn elevenlabs_scribe_and_tts() {
    let m = Mock::start(|r| {
        if r.path == "/v1/speech-to-text" {
            json(
                200,
                j!({"language_code":"hin","text":"haan bilkul","words":[
                    {"text":"haan","start":0.0,"end":0.3,"type":"word"},
                    {"text":" ","start":0.3,"end":0.35,"type":"spacing"},
                    {"text":"bilkul","start":0.35,"end":0.8,"type":"word","logprob":-0.1}]}),
            )
        } else {
            bytes("audio/mpeg", b"ID3fakeaudio")
        }
    });
    let s = spec("elevenlabs", &format!("{}/v1", m.base), "xi");
    let a = build_asr(&s).unwrap();
    let t = a.transcribe_detailed(&pcm(1.0), &opts(Some("hi"))).unwrap();
    assert_eq!(t.transcript.text(), "haan bilkul");
    assert_eq!(t.transcript.language, "hi");
    let r = &m.requests()[0];
    assert_eq!(r.header("xi-api-key"), Some("xi"));
    assert_eq!(r.form("model_id").as_deref(), Some("scribe_v1"));
    assert_eq!(r.form("timestamps_granularity").as_deref(), Some("word"));

    let tts = build_tts(&s).unwrap();
    let au = tts.synthesize("namaste", "hi", Some("voice123")).unwrap();
    assert_eq!(au.bytes, b"ID3fakeaudio");
    let r = &m.requests()[1];
    assert_eq!(
        r.path,
        "/v1/text-to-speech/voice123?output_format=mp3_44100_128"
    );
    assert_eq!(r.json()["text"], "namaste");
}

#[test]
fn gemini_transcribe_and_chat() {
    let m = Mock::start(|r| {
        let b = r.json();
        if b.get("systemInstruction").is_some() {
            json(
                200,
                j!({"candidates":[{"content":{"parts":[{"text":"[\"Hello, world.\"]"}]}}]}),
            )
        } else {
            json(
                200,
                j!({"candidates":[{"content":{"parts":[{"text":
                    "```json\n{\"language\":\"hi\",\"words\":[{\"text\":\"kya\",\"start\":0.1,\"end\":0.4},{\"text\":\"haal\",\"start\":0.5,\"end\":9.0}]}\n```"}]}}]}),
            )
        }
    });
    let s = spec("gemini", &format!("{}/v1beta", m.base), "AIzaTEST");
    let a = build_asr(&s).unwrap();
    let mut o = opts(Some("hi"));
    o.roman = true;
    let t = a.transcribe_detailed(&pcm(2.0), &o).unwrap();
    assert!(t.needs_alignment, "model-written times are estimates");
    assert!(t.roman);
    assert_eq!(t.transcript.words.len(), 2);
    assert_eq!(t.transcript.words[1].end, 2.0, "clamped to clip");
    let r = &m.requests()[0];
    assert_eq!(r.path, "/v1beta/models/gemini-2.5-flash:generateContent");
    assert_eq!(r.header("x-goog-api-key"), Some("AIzaTEST"));
    let b = r.json();
    assert_eq!(
        b["contents"][0]["parts"][0]["inline_data"]["mime_type"],
        "audio/wav"
    );
    assert!(b["contents"][0]["parts"][1]["text"]
        .as_str()
        .unwrap()
        .contains("Roman"));

    let llm = build_llm(&s).unwrap();
    let lines = vec!["hello world".to_string()];
    let out = llm
        .run(&TextRequest {
            task: TextTask::Polish,
            lines: &lines,
            source_lang: "en",
            target_lang: None,
        })
        .unwrap();
    assert_eq!(out, vec!["Hello, world."]);
}

#[test]
fn sarvam_chunks_timestamps_and_language() {
    let calls = Arc::new(AtomicUsize::new(0));
    let c2 = calls.clone();
    let m = Mock::start(move |r| {
        let n = c2.fetch_add(1, Ordering::SeqCst);
        assert_eq!(r.path, "/speech-to-text");
        json(
            200,
            j!({"transcript":format!("w{n}"),"language_code":"ta-IN","timestamps":{
                "words":[format!("w{n}"), "two words"],"start_time_seconds":[1.0, 2.0],"end_time_seconds":[1.5, 3.0]}}),
        )
    });
    let a = build_asr(&spec("sarvam", &m.base, "sv")).unwrap();
    let t = a.transcribe_detailed(&pcm(60.0), &opts(None)).unwrap();
    let reqs = m.requests();
    assert_eq!(reqs.len(), 3, "60 s → three ≤25 s chunks");
    assert_eq!(reqs[0].header("api-subscription-key"), Some("sv"));
    assert_eq!(reqs[0].form("language_code").as_deref(), Some("unknown"));
    assert_eq!(
        reqs[1].form("language_code").as_deref(),
        Some("ta-IN"),
        "detected language reused"
    );
    assert_eq!(reqs[0].form("model").as_deref(), Some("saarika:v2.5"));
    assert_eq!(t.transcript.language, "ta");
    assert!(t.needs_alignment, "phrase timestamps were spread");
    assert_eq!(t.transcript.words.len(), 9);
    // second chunk offset > 20 s, times monotonic
    assert!(t.transcript.words[3].start > 20.0);
    assert!(t
        .transcript
        .words
        .windows(2)
        .all(|w| w[0].start <= w[1].start));
}

#[test]
fn sarvam_transliterate_translate_tts() {
    let m = Mock::start(|r| match r.path.as_str() {
        "/transliterate" => {
            let b = r.json();
            assert_eq!(b["source_language_code"], "hi-IN");
            assert_eq!(b["target_language_code"], "en-IN");
            json(
                200,
                j!({"transliterated_text": format!("roman({})", b["input"].as_str().unwrap())}),
            )
        }
        "/translate" => {
            let b = r.json();
            assert_eq!(b["target_language_code"], "en-IN");
            json(200, j!({"translated_text":"hello"}))
        }
        "/text-to-speech" => json(200, j!({"audios":["UklGRg=="]})),
        _ => json(404, j!({})),
    });
    let s = spec("sarvam", &m.base, "sv");
    let llm = build_llm(&s).unwrap();
    let lines = vec!["नमस्ते".to_string(), "".to_string(), "दोस्त".to_string()];
    let out = llm
        .run(&TextRequest {
            task: TextTask::TransliterateRoman,
            lines: &lines,
            source_lang: "hi",
            target_lang: None,
        })
        .unwrap();
    assert_eq!(out, vec!["roman(नमस्ते)", "", "roman(दोस्त)"]);
    assert_eq!(m.requests().len(), 2, "empty line not sent");
    let out = llm
        .run(&TextRequest {
            task: TextTask::Translate,
            lines: &lines[..1],
            source_lang: "hi",
            target_lang: Some("en"),
        })
        .unwrap();
    assert_eq!(out, vec!["hello"]);
    let au = build_tts(&s).unwrap().synthesize("x", "hi", None).unwrap();
    assert_eq!(au.bytes, b"RIFF");
}

#[test]
fn openai_chat_text_tasks_and_tts() {
    let m = Mock::start(|r| match r.path.as_str() {
        "/v1/chat/completions" => {
            let b = r.json();
            let n: Vec<String> =
                serde_json::from_str(b["messages"][1]["content"].as_str().unwrap()).unwrap();
            let out: Vec<String> = n.iter().map(|s| format!("{s}!")).collect();
            json(
                200,
                j!({"choices":[{"message":{"role":"assistant","content":serde_json::to_string(&out).unwrap()}}]}),
            )
        }
        "/v1/audio/speech" => bytes("audio/mpeg", b"mp3"),
        _ => json(404, j!({})),
    });
    let s = spec("openrouter", &format!("{}/v1", m.base), "sk-or-x");
    let llm = build_llm(&s).unwrap();
    let lines = vec!["a".to_string(), "b".to_string()];
    let out = llm
        .run(&TextRequest {
            task: TextTask::Translate,
            lines: &lines,
            source_lang: "hi",
            target_lang: Some("en"),
        })
        .unwrap();
    assert_eq!(out, vec!["a!", "b!"]);
    let b = m.requests()[0].json();
    assert_eq!(b["model"], "openrouter/auto");
    assert!(b["messages"][0]["content"]
        .as_str()
        .unwrap()
        .contains("English"));
    assert_eq!(
        m.requests()[0].header("authorization"),
        Some("Bearer sk-or-x")
    );
    let au = build_tts(&spec("openai", &format!("{}/v1", m.base), "sk"))
        .unwrap()
        .synthesize("hi", "en", None)
        .unwrap();
    assert_eq!(au.bytes, b"mp3");
    assert_eq!(m.requests()[1].json()["voice"], "alloy");
}

#[test]
fn llm_wrong_line_count_is_an_error() {
    let m = Mock::start(|_| {
        json(
            200,
            j!({"choices":[{"message":{"content":"[\"only one\"]"}}]}),
        )
    });
    let llm = build_llm(&spec("lmstudio", &format!("{}/v1", m.base), "")).unwrap();
    let lines = vec!["a".to_string(), "b".to_string()];
    let e = llm
        .run(&TextRequest {
            task: TextTask::Polish,
            lines: &lines,
            source_lang: "en",
            target_lang: None,
        })
        .unwrap_err();
    assert_eq!(e.code(), "provider_bad_response");
}

#[test]
fn http_errors_are_classified() {
    let m = Mock::start(|r| match r.path.as_str() {
        "/a/audio/transcriptions" => json(401, j!({"error":"bad key"})),
        "/b/audio/transcriptions" => json(429, j!({"error":"slow down"})),
        _ => json(500, j!({"error":"boom"})),
    });
    let e = |p: &str| {
        let a = build_asr(&spec("openai", &format!("{}/{p}", m.base), "k")).unwrap();
        a.transcribe_detailed(&pcm(0.2), &opts(None)).unwrap_err()
    };
    assert_eq!(e("a").code(), "provider_auth");
    assert_eq!(e("b").code(), "provider_rate_limited");
    let c = e("c");
    assert_eq!(c.code(), "provider_http");
    assert!(c.to_string().contains("boom"));
    // nothing listening
    let dead = build_asr(&spec("openai", "http://127.0.0.1:9/v1", "k")).unwrap();
    assert_eq!(
        dead.transcribe_detailed(&pcm(0.2), &opts(None))
            .unwrap_err()
            .code(),
        "provider_unreachable"
    );
    assert!(build_asr(&spec("anthropic", "", "k")).is_err());
    assert!(build_asr(&spec("nope", "", "k")).is_err());
}

#[test]
fn keys_never_serialised_or_debug_printed() {
    let mut s = spec("groq", "", "gsk_SECRET");
    s.model = Some("m".into());
    let out = serde_json::to_string(&s).unwrap();
    assert!(!out.contains("SECRET"));
    assert!(!format!("{s:?}").contains("SECRET"));
    let back: ProviderSpec = serde_json::from_str(
        r#"{"kind":"groq","base_url":"","api_key":"gsk_SECRET","model":null}"#,
    )
    .unwrap();
    assert_eq!(back.api_key, "gsk_SECRET", "accepted on input");
    assert_eq!(back.base(), "https://api.groq.com/openai/v1");
    assert_eq!(
        spec("ollama", "http://h:11434/", "").base(),
        "http://h:11434/v1"
    );
}

fn fake(lang: &str, text: &str) -> Arc<dyn Asr> {
    Arc::new(FakeAsr {
        words: text
            .split_whitespace()
            .enumerate()
            .map(|(i, w)| Word::new(w, i as f64, i as f64 + 0.5))
            .collect(),
        language: lang.into(),
    })
}

#[test]
fn fallback_chain_byok_then_builtin() {
    let m = Mock::start(|r| {
        if r.path.starts_with("/dead") {
            json(500, j!({}))
        } else {
            json(200, j!({"words":[{"word":"ok","start":0,"end":0.3}]}))
        }
    });
    let mut bad = spec("openai-compatible", &format!("{}/dead", m.base), "");
    bad.name = Some("broken-local".into());
    let good = spec("groq", &format!("{}/v1", m.base), "g");
    let provs = vec![bad, good];
    let chain = vec![
        Target::byok("broken-local"),
        Target::byok("groq"),
        Target::builtin(BuiltinEngine::Whisper),
    ];
    let (f, problems) = FallbackAsr::from_chain(&chain, &provs, fake("en", "builtin"), false);
    assert!(problems.is_empty());
    assert!(!f.all_byok());
    let t = f.transcribe(&pcm(0.5), &opts(None)).unwrap();
    assert_eq!(t.text(), "ok");
    let s = f.served();
    assert_eq!(s.by, "groq");
    assert!(s.byok);
    assert_eq!(s.errors.len(), 1);
    assert!(s.errors[0].starts_with("broken-local"));

    // all BYOK fail → builtin serves
    let (f, _) = FallbackAsr::from_chain(
        &[
            Target::byok("broken-local"),
            Target::builtin(BuiltinEngine::IndicConformer),
        ],
        &provs,
        fake("ta", "வணக்கம்"),
        false,
    );
    f.transcribe(&pcm(0.5), &opts(Some("ta"))).unwrap();
    assert_eq!(f.served().by, "builtin:indic_conformer");
    assert!(!f.served().byok);
}

#[test]
fn routing_profile_drives_chain_and_apex_roman() {
    let mut p = RoutingProfile::default();
    // default Hindi Roman chain: native ASR + our transliterator (no Apex)
    let r = p.resolve(Some("hi"), Task::TransliterateRoman, &[]);
    assert_eq!(
        r.chain,
        vec![Target::builtin(BuiltinEngine::VaakyaTranslit)]
    );
    // Apex is opt-in: a user rule puts it first (only used when roman requested)
    p.set(
        "hi",
        Task::TransliterateRoman,
        vec![
            Target::builtin(BuiltinEngine::Apex),
            Target::builtin(BuiltinEngine::VaakyaTranslit),
        ],
    );
    let r = p.resolve(Some("hi"), Task::TransliterateRoman, &[]);
    assert_eq!(r.chain[0], Target::builtin(BuiltinEngine::Apex));
    let (f, _) = FallbackAsr::from_chain(&r.chain, &[], fake("hi", "kya haal hai"), true);
    f.transcribe(&pcm(1.0), &opts(Some("hi"))).unwrap();
    assert!(f.served().roman, "Latin output from the Roman engine");
    // without roman the Apex step is skipped and translit is text-only → empty chain
    let (f, _) = FallbackAsr::from_chain(&r.chain, &[], fake("hi", "x"), false);
    assert!(f.is_empty());
    assert!(f.transcribe(&pcm(0.2), &opts(None)).is_err());

    // user switches Tamil to a BYOK key; missing key → defaults
    p.set("ta", Task::Transcribe, vec![Target::byok("sarvam")]);
    let r = p.resolve(Some("ta"), Task::Transcribe, &[]);
    assert_eq!(r.chain[0], Target::builtin(BuiltinEngine::IndicConformer));
    let (f, _) = FallbackAsr::from_chain(
        &p.resolve(
            Some("ta"),
            Task::Transcribe,
            &[spec("sarvam", "http://127.0.0.1:9", "k")],
        )
        .chain,
        &[spec("sarvam", "http://127.0.0.1:9", "k")],
        fake("ta", "x"),
        false,
    );
    assert!(f.all_byok());
}
