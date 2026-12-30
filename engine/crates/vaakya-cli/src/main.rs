//! `vaakya` command-line tool: run the engine on files without the server.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use vaakya_asr::Asr;
use vaakya_core::export::{self, AssOptions, Format};
use vaakya_core::segment::{self, SegmentParams};
use vaakya_core::translit::{self, Lang, RomanOptions};
use vaakya_core::trim::{self, TrimParams};
use vaakya_core::{audio, config, vad};

const USAGE: &str = "usage:
  vaakya transcribe <media> --model <ggml.bin> [--lang hi] [--script native|roman] [--format srt|vtt|ass|json] [--threads N]
  vaakya trim <media> --model <ggml.bin> [--lang hi] [--out trimmed.mp4] [--aggressive]
  vaakya romanize <lang> [--iso] <text...>
  vaakya eval-translit <gold.tsv>
  vaakya vad <media>";

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        println!("{} engine\n{USAGE}", config::PRODUCT_NAME);
        return Ok(());
    };
    match cmd.as_str() {
        "romanize" => {
            let lang = args
                .get(1)
                .and_then(|c| Lang::from_code(c))
                .context("unknown language code")?;
            let text = args[2..].join(" ");
            println!(
                "{}",
                translit::romanize(&text, lang, &RomanOptions::default())
            );
        }
        "eval-translit" => {
            let p = args.get(1).context("gold path")?;
            let r = translit::eval::evaluate(&std::fs::read_to_string(p)?);
            println!("{}", serde_json::to_string_pretty(&r)?);
        }
        "vad" => {
            let pcm = audio::decode_to_pcm(Path::new(args.get(1).context("media")?))?;
            let sp = vad::speech_spans(&pcm, &vad::VadParams::default());
            println!("{}", serde_json::to_string_pretty(&sp)?);
        }
        "transcribe" | "trim" => {
            let media = PathBuf::from(args.get(1).context("media path")?);
            let model = arg(&args, "--model").context("--model required")?;
            let lang = arg(&args, "--lang");
            let threads: i32 = arg(&args, "--threads")
                .and_then(|t| t.parse().ok())
                .unwrap_or(2);
            let pcm = audio::decode_to_pcm(&media)?;
            let asr = vaakya_asr::WhisperAsr::load(Path::new(&model))?;
            let t0 = std::time::Instant::now();
            let tr = asr.transcribe(
                &pcm,
                &vaakya_asr::AsrOptions {
                    language: lang.clone(),
                    threads,
                    ..Default::default()
                },
            )?;
            let secs = t0.elapsed().as_secs_f64();
            eprintln!(
                "asr: {:.1}s audio in {:.1}s (RTF {:.2}x realtime), lang={}",
                tr.duration,
                secs,
                tr.duration / secs.max(1e-9),
                tr.language
            );
            let l = Lang::from_code(&tr.language);
            if cmd == "trim" {
                let sil = vad::silence_spans(&pcm, &vad::VadParams::default());
                let p = TrimParams {
                    aggressive_fillers: args.iter().any(|a| a == "--aggressive"),
                    ..Default::default()
                };
                let plan = trim::plan(&tr.words, tr.duration, Some(&sil), l, &p);
                if let Some(out) = arg(&args, "--out") {
                    let has_video = media.extension().is_some_and(|e| {
                        matches!(e.to_str(), Some("mp4" | "mov" | "mkv" | "webm"))
                    });
                    plan.render(&media, Path::new(&out), has_video)?;
                }
                println!("{}", serde_json::to_string_pretty(&plan)?);
            } else {
                let words = match (arg(&args, "--script").as_deref(), l) {
                    (Some("roman"), Some(l)) => segment::map_text(&tr.words, |t| {
                        translit::romanize(t, l, &RomanOptions::default())
                    }),
                    (Some("roman"), None) => bail!("roman script needs an Indic language"),
                    _ => tr.words.clone(),
                };
                let cues = segment::segment(&words, &SegmentParams::default());
                let fmt = Format::parse(&arg(&args, "--format").unwrap_or_else(|| "srt".into()))
                    .context("bad format")?;
                let out = match fmt {
                    Format::Srt => export::to_srt(&cues),
                    Format::Vtt => export::to_vtt(&cues, Some(&words)),
                    Format::Ass => export::to_ass(&cues, Some(&words), &AssOptions::default()),
                    Format::Json => export::to_json(&cues, &words),
                };
                print!("{out}");
            }
        }
        _ => {
            println!("{USAGE}");
        }
    }
    Ok(())
}
