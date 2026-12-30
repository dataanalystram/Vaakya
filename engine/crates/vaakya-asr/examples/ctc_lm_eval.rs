//! Decoder experiments (not shipped): runs the IndicConformer encoder once per
//! file and decodes the CTC output several ways — greedy, beam without LM, and
//! beam + word trigram LM over a grid of (alpha, beta). One JSON line per file.
//!
//! ctc_lm_eval --indic-dir D [--lm-dir L] [--grid a:b,a:b,...] [--beam N]
//!             [--threads N] LANG:FILE...

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;
use vaakya_asr::ctc::BeamOptions;
use vaakya_asr::{Decoding, IndicConformerAsr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut dir = PathBuf::from("../models/indicconformer-600m");
    let mut lm_dir: Option<PathBuf> = None;
    let mut grid = vec![(0.5f32, 1.0f32)];
    let mut beam = 16usize;
    let mut threads = 2usize;
    let mut items = vec![];
    while let Some(a) = args.next() {
        match a.as_str() {
            "--indic-dir" => dir = args.next().ok_or("--indic-dir")?.into(),
            "--lm-dir" => lm_dir = Some(args.next().ok_or("--lm-dir")?.into()),
            "--beam" => beam = args.next().ok_or("--beam")?.parse()?,
            "--threads" => threads = args.next().ok_or("--threads")?.parse()?,
            "--grid" => {
                grid = args
                    .next()
                    .ok_or("--grid")?
                    .split(',')
                    .map(|p| {
                        let (a, b) = p.split_once(':').unwrap_or((p, "0"));
                        (a.parse().unwrap_or(0.5), b.parse().unwrap_or(0.0))
                    })
                    .collect()
            }
            _ => items.push(a),
        }
    }
    let mut asr = IndicConformerAsr::load(&dir, Decoding::Ctc, threads)?;
    let n_lm = lm_dir.as_ref().map(|d| asr.load_lms(d)).unwrap_or(0);
    eprintln!("loaded; {n_lm} LMs");
    for it in items {
        let (lang, file) = it.split_once(':').ok_or("expected LANG:FILE")?;
        let pcm = vaakya_core::audio::decode_to_pcm(std::path::Path::new(file))?;
        let t = Instant::now();
        let chunks = asr.ctc_logprobs_chunks(&pcm, lang)?;
        let enc_s = t.elapsed().as_secs_f64();
        let mut out: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        let has_lm = asr.lms.contains_key(lang);
        let base = BeamOptions {
            beam,
            ..Default::default()
        };
        let mut variants: Vec<(String, Option<BeamOptions>, bool)> = vec![
            ("greedy".into(), None, false),
            ("beam".into(), Some(base), false),
        ];
        if has_lm {
            for (a, b) in &grid {
                let o = BeamOptions {
                    alpha: *a,
                    beta: *b,
                    ..base
                };
                variants.push((format!("lm_a{a}_b{b}"), Some(o), true));
            }
        }
        for (name, b, use_lm) in variants {
            asr.beam = b;
            let saved = if use_lm { None } else { asr.lms.remove(lang) };
            let t = Instant::now();
            let words: Vec<String> = chunks
                .iter()
                .flat_map(|(lp, off)| asr.decode_ctc(lp, lang, *off))
                .map(|w| vaakya_asr::postproc::normalise_native(&w.text))
                .collect();
            let dec_s = t.elapsed().as_secs_f64();
            if let Some(l) = saved {
                asr.lms.insert(lang.to_string(), l);
            }
            out.insert(
                name,
                serde_json::json!({"text": words.join(" "), "decode_s": dec_s}),
            );
        }
        println!(
            "{}",
            serde_json::json!({"file": file, "lang": lang, "audio_s": pcm.len() as f64 / 16000.0,
                "encode_s": enc_s, "variants": out})
        );
    }
    Ok(())
}
