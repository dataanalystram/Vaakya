//! Speech-translation measurement driver (not shipped). Same output format as
//! `asr_eval` (one JSON line per file + a summary line) but with `--translate`
//! so the built-in Whisper speech→English path can be measured.
//!
//! st_eval --backend whisper|indic-ctc [--translate] [--whisper-model M]
//!         [--indic-dir D] [--threads N] LANG:FILE...

use std::path::PathBuf;
use std::time::Instant;
use vaakya_asr::{Asr, AsrOptions, Decoding, IndicConformerAsr, WhisperAsr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut backend = "whisper".to_string();
    let mut indic_dir = PathBuf::from("../models/indicconformer-600m");
    let mut whisper = PathBuf::from("../models/ggml-large-v3-turbo-q5_0.bin");
    let mut threads = 2usize;
    let mut translate = false;
    let mut items = vec![];
    while let Some(a) = args.next() {
        match a.as_str() {
            "--backend" => backend = args.next().ok_or("--backend")?,
            "--indic-dir" => indic_dir = args.next().ok_or("--indic-dir")?.into(),
            "--whisper-model" => whisper = args.next().ok_or("--whisper-model")?.into(),
            "--threads" => threads = args.next().ok_or("--threads")?.parse()?,
            "--translate" => translate = true,
            _ => items.push(a),
        }
    }
    let t0 = Instant::now();
    let asr: Box<dyn Asr> = match backend.as_str() {
        "whisper" => Box::new(WhisperAsr::load(&whisper)?),
        "indic-ctc" => Box::new(IndicConformerAsr::load(&indic_dir, Decoding::Ctc, threads)?),
        b => return Err(format!("unknown backend {b}").into()),
    };
    let load_s = t0.elapsed().as_secs_f64();
    let (mut total_audio, mut total_asr) = (0.0, 0.0);
    for it in items {
        let (lang, file) = it.split_once(':').ok_or("expected LANG:FILE")?;
        let pcm = vaakya_core::audio::decode_to_pcm(std::path::Path::new(file))?;
        let audio_s = pcm.len() as f64 / 16_000.0;
        let opts = AsrOptions {
            language: Some(lang.to_string()),
            translate,
            threads: threads as i32,
            ..Default::default()
        };
        let t = Instant::now();
        let tr = asr.transcribe(&pcm, &opts)?;
        let asr_s = t.elapsed().as_secs_f64();
        total_audio += audio_s;
        total_asr += asr_s;
        println!(
            "{}",
            serde_json::json!({"file": file, "lang": lang, "backend": asr.name(),
                "translate": translate, "text": tr.text(), "words": tr.words,
                "audio_s": audio_s, "asr_s": asr_s})
        );
    }
    println!(
        "{}",
        serde_json::json!({"summary": true, "backend": backend, "translate": translate,
            "load_s": load_s, "audio_s": total_audio, "asr_s": total_asr})
    );
    Ok(())
}
