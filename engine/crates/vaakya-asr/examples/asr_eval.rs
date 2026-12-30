//! Measurement driver (not shipped): loads one backend once, transcribes many
//! files, prints one JSON line per file plus a final summary line with load time
//! and peak RSS. Used by scripts/measure_indic.py.
//!
//! asr_eval --backend indic-ctc|indic-rnnt|whisper|routed [--indic-dir D]
//!          [--whisper-model M] [--threads N] LANG:FILE...
//! LANG may be "auto" (routed/whisper only).

use std::path::PathBuf;
use std::time::Instant;
use vaakya_asr::{Asr, AsrOptions, Decoding, IndicConformerAsr, RoutedAsr, WhisperAsr};

fn peak_rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<f64>().ok())
        })
        .map(|kb| kb / 1024.0)
        .unwrap_or(-1.0)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut backend = "indic-ctc".to_string();
    let mut indic_dir = PathBuf::from("../models/indicconformer-600m");
    let mut whisper = PathBuf::from("../models/ggml-large-v3-turbo-q5_0.bin");
    let mut threads = 2usize;
    let mut items = vec![];
    while let Some(a) = args.next() {
        match a.as_str() {
            "--backend" => backend = args.next().ok_or("--backend")?,
            "--indic-dir" => indic_dir = args.next().ok_or("--indic-dir")?.into(),
            "--whisper-model" => whisper = args.next().ok_or("--whisper-model")?.into(),
            "--threads" => threads = args.next().ok_or("--threads")?.parse()?,
            _ => items.push(a),
        }
    }
    let t0 = Instant::now();
    let indic = |d: Decoding| IndicConformerAsr::load(&indic_dir, d, threads);
    let asr: Box<dyn Asr> = match backend.as_str() {
        "indic-ctc" => Box::new(indic(Decoding::Ctc)?),
        "indic-rnnt" => Box::new(indic(Decoding::Rnnt)?),
        "whisper" => Box::new(WhisperAsr::load(&whisper)?),
        "routed" => Box::new(RoutedAsr::new(
            Some(Box::new(indic(Decoding::Rnnt)?)),
            Box::new(WhisperAsr::load(&whisper)?),
        )),
        b => return Err(format!("unknown backend {b}").into()),
    };
    let load_s = t0.elapsed().as_secs_f64();
    let mut total_audio = 0.0;
    let mut total_asr = 0.0;
    for it in items {
        let (lang, file) = it.split_once(':').ok_or("expected LANG:FILE")?;
        let pcm = vaakya_core::audio::decode_to_pcm(std::path::Path::new(file))?;
        let audio_s = pcm.len() as f64 / 16_000.0;
        let opts = AsrOptions {
            language: (lang != "auto").then(|| lang.to_string()),
            threads: threads as i32,
            ..Default::default()
        };
        let t = Instant::now();
        let tr = asr.transcribe(&pcm, &opts)?;
        let asr_s = t.elapsed().as_secs_f64();
        total_audio += audio_s;
        total_asr += asr_s;
        let line = serde_json::json!({
            "file": file, "lang": lang, "backend": asr.name(), "detected": tr.language,
            "text": tr.text(), "words": tr.words, "audio_s": audio_s, "asr_s": asr_s,
        });
        println!("{line}");
    }
    println!(
        "{}",
        serde_json::json!({"summary": true, "backend": backend, "load_s": load_s,
            "audio_s": total_audio, "asr_s": total_asr,
            "rtf_x": if total_asr > 0.0 { total_audio / total_asr } else { 0.0 },
            "peak_rss_mb": peak_rss_mb()})
    );
    Ok(())
}
