use std::path::PathBuf;
use std::sync::Arc;
use vaakya_asr::{Asr, FakeAsr};
use vaakya_server::{router, AppState, Config};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = env("VAAKYA_ENGINE_TOKEN", "");
    anyhow::ensure!(
        token.len() >= 16,
        "VAAKYA_ENGINE_TOKEN must be set (>=16 chars)"
    );
    let cfg = Config {
        data_dir: PathBuf::from(env("VAAKYA_DATA_DIR", "./var")),
        media_root: PathBuf::from(env("VAAKYA_MEDIA_ROOT", "./var/media")),
        token,
        threads: env("VAAKYA_THREADS", "2").parse().unwrap_or(2),
        max_upload_bytes: env("VAAKYA_MAX_UPLOAD_MB", "2048")
            .parse::<usize>()
            .unwrap_or(2048)
            * 1024
            * 1024,
        require_signed: env("VAAKYA_REQUIRE_SIGNED", "0") == "1",
        // VAAKYA_ALLOW_PRIVATE_FETCH=1 (dev only), VAAKYA_FETCH_MAX_MB, VAAKYA_FETCH_TIMEOUT_SECS
        fetch: vaakya_server::remote::FetchConfig::from_env(),
    };
    if cfg.fetch.allow_private {
        eprintln!("WARNING: VAAKYA_ALLOW_PRIVATE_FETCH=1 — media_url may reach private networks (dev only)");
    }
    // VAAKYA_ASR=fake → deterministic words from VAAKYA_FAKE_WORDS (JSON [{text,start,end}]) for UI tests.
    let asr: Arc<dyn Asr> = if env("VAAKYA_ASR", "whisper") == "fake" {
        let words = match std::env::var("VAAKYA_FAKE_WORDS") {
            Ok(p) => serde_json::from_slice(&std::fs::read(p)?)?,
            Err(_) => vec![],
        };
        Arc::new(FakeAsr {
            words,
            language: env("VAAKYA_FAKE_LANG", "en"),
        })
    } else {
        load_asr(&env("VAAKYA_ASR", default_asr()))?
    };
    let ff = vaakya_server::routes::ffmpeg_version();
    if ff["ok"] != true {
        eprintln!("WARNING: ffmpeg {} on PATH; Vaakya needs ffmpeg 7 or newer (timeline export crashes on 6.1). Use scripts/fetch_ffmpeg.sh or the engine image.", ff["version"]);
    }
    let st = AppState::start(cfg, asr)?;
    let bind = env("VAAKYA_BIND", "127.0.0.1:8787");
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    eprintln!(
        "{} engine listening on {bind}",
        vaakya_core::config::PRODUCT_NAME
    );
    axum::serve(listener, router(st))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn default_asr() -> &'static str {
    if cfg!(feature = "whisper") {
        "whisper"
    } else {
        "tiny"
    }
}

/// VAAKYA_ASR: `whisper` (VAAKYA_MODEL, ggml file) or `tiny` (VAAKYA_TINYASR_DIR, TinyASR packs; Indian languages).
fn load_asr(kind: &str) -> anyhow::Result<Arc<dyn Asr>> {
    match kind {
        #[cfg(feature = "whisper")]
        "whisper" => {
            let model = PathBuf::from(env("VAAKYA_MODEL", "./models/ggml-base.bin"));
            Ok(Arc::new(vaakya_asr::WhisperAsr::load(&model)?))
        }
        #[cfg(feature = "tinyasr")]
        "tiny" => {
            let dir = PathBuf::from(env("VAAKYA_TINYASR_DIR", "./models/tinyasr"));
            let threads = env("VAAKYA_THREADS", "2").parse().unwrap_or(2);
            Ok(Arc::new(vaakya_asr::TinyAsr::load_dir(&dir, threads)?))
        }
        other => anyhow::bail!(
            "VAAKYA_ASR={other} is not built into this engine (features: whisper, tinyasr)"
        ),
    }
}
