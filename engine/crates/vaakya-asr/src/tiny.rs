//! Telegram TinyASR backend (Apache-2.0, pure Rust, INT4 Zipformer packs of ~30–38 MiB).
//!
//! Measured on our FLEURS test clips (reports/ASR_TINYASR_VS_INDICCONFORMER.md, 2026-12-30): pooled WER 0.149 vs
//! IndicConformer 0.189 on the same 70 clips / 12 Indic languages, ~27x real time on 2 vCPU, ~100 MB RAM. It writes
//! punctuation and capitals, gives word times, and identifies the spoken language with `tinylid`.
//!
//! A model directory holds the runtime packs uncompressed (`hi-mr-ur.tzf`, `ta-te-kn-ml.tzf`, ...), Silero VAD
//! (`silero_vad.onnx`), and optionally `tinylid.bin` (language ID) and `tinypar.tpar` (paragraphs). Each pack knows
//! a few languages; a request goes to the pack that has its language.

use std::path::Path;

use crate::{Asr, AsrError, AsrOptions};
use vaakya_core::{Transcript, Word};

/// One loaded recognizer pack and the language codes it serves.
struct Pack {
    file: String,
    langs: Vec<String>,
    models: tinyasr::Models,
}

pub struct TinyAsr {
    packs: Vec<Pack>,
    lid: Option<tinyasr::lid::Model>,
    beam: usize,
}

/// The base code of a TinyASR language code ("hi-Deva" -> "hi", "uz-Cyrl" -> "uz").
fn base(code: &str) -> &str {
    code.split(['-', '_']).next().unwrap_or(code)
}

/// Index of the first pack (in `packs`, each a list of codes) that serves `lang` (any case; base code matches).
fn pack_for(packs: &[Vec<String>], lang: &str) -> Option<usize> {
    let l = lang.trim().to_ascii_lowercase();
    packs.iter().position(|codes| {
        codes.iter().any(|c| {
            let c = c.to_ascii_lowercase();
            c == l || base(&c) == l
        })
    })
}

/// Turns TinyASR words into ours: a word marked `join` is written without a space before it, so it is glued to the
/// previous word (Khmer syllables, Chinese characters); empty words are dropped.
fn map_words(words: &[tinyasr::Word]) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::with_capacity(words.len());
    // tinyasr closes a quote it never opened at some sentence ends (FLEURS te/ml: "పిలుస్తారు.'"): seen on real
    // clips 2026-12-30. An apostrophe right after . ? ! with no opening quote in the piece is dropped.
    let opened = words
        .iter()
        .any(|w| w.text.starts_with(['\'', '‘', '"', '“']));
    for w in words {
        let cleaned;
        let mut text = w.text.trim();
        if !opened {
            if let Some(t) = text.strip_suffix(['\'', '’']) {
                if t.ends_with(['.', '?', '!', '।']) {
                    cleaned = t.to_string();
                    text = &cleaned;
                }
            }
        }
        if text.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(prev) if w.join => {
                prev.text.push_str(text);
                prev.end = prev.end.max(w.end as f64);
            }
            _ => out.push(Word {
                text: text.to_string(),
                start: w.start as f64,
                end: (w.end as f64).max(w.start as f64),
                prob: 1.0,
            }),
        }
    }
    out
}

impl TinyAsr {
    /// Loads every `*.tzf` pack in `dir` with `threads` threads each. Needs `silero_vad.onnx`; `tinylid.bin` and
    /// `tinypar.tpar` are used when present.
    pub fn load_dir(dir: &Path, threads: usize) -> Result<Self, AsrError> {
        let vad_path = dir.join("silero_vad.onnx");
        let vad = std::fs::read(&vad_path)
            .map_err(|e| AsrError::Model(format!("{}: {e}", vad_path.display())))?;
        let par = std::fs::read(dir.join("tinypar.tpar")).ok();
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| AsrError::Model(format!("{}: {e}", dir.display())))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "tzf"))
            .collect();
        files.sort();
        if files.is_empty() {
            return Err(AsrError::Model(format!(
                "no .tzf packs in {} (unzip the .tzf.gz files)",
                dir.display()
            )));
        }
        let mut packs = vec![];
        for f in files {
            let asr =
                std::fs::read(&f).map_err(|e| AsrError::Model(format!("{}: {e}", f.display())))?;
            let mut models = tinyasr::Models::load(tinyasr::Files {
                asr: &asr,
                vad: &vad,
            })
            .map_err(|e| AsrError::Model(format!("{}: {e}", f.display())))?;
            models.set_threads(threads.max(1));
            if let Some(p) = &par {
                models
                    .set_para(Some(p))
                    .map_err(|e| AsrError::Model(format!("tinypar: {e}")))?;
            }
            let langs = models.langs().iter().map(|s| s.to_string()).collect();
            let file = f
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            packs.push(Pack {
                file,
                langs,
                models,
            });
        }
        let lid = match std::fs::read(dir.join("tinylid.bin")) {
            Ok(b) => {
                let mut m = tinyasr::lid::Model::from_bytes(&b)
                    .map_err(|e| AsrError::Model(format!("tinylid: {e}")))?;
                m.set_vad(&vad)
                    .map_err(|e| AsrError::Model(format!("tinylid vad: {e}")))?;
                Some(m)
            }
            Err(_) => None,
        };
        Ok(Self {
            packs,
            lid,
            beam: tinyasr::DEFAULT_BEAM,
        })
    }

    /// Beam width of the decode (1 = greedy, fastest; default 4, the measured setting).
    pub fn with_beam(mut self, beam: usize) -> Self {
        self.beam = beam.max(1);
        self
    }

    /// Every language code the loaded packs serve, base codes deduplicated ("hi", "mr", "ur", "ta", ...).
    pub fn languages(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        for p in &self.packs {
            for c in &p.langs {
                let b = base(c).to_string();
                if !v.contains(&b) {
                    v.push(b);
                }
            }
        }
        v
    }

    /// Pack file names, for logs and /health.
    pub fn pack_files(&self) -> Vec<&str> {
        self.packs.iter().map(|p| p.file.as_str()).collect()
    }

    fn pack_index(&self, lang: &str) -> Option<usize> {
        let codes: Vec<Vec<String>> = self.packs.iter().map(|p| p.langs.clone()).collect();
        pack_for(&codes, lang)
    }
}

impl Asr for TinyAsr {
    fn name(&self) -> &str {
        "tinyasr"
    }

    fn transcribe(&self, pcm: &[f32], o: &AsrOptions) -> Result<Transcript, AsrError> {
        if o.translate {
            return Err(AsrError::Inference("tinyasr does not translate".into()));
        }
        let lang = match &o.language {
            Some(l) => l.clone(),
            None => self
                .detect_language(pcm, o.threads)
                .ok_or_else(|| AsrError::Inference("no language given and none detected".into()))?,
        };
        let k = self.pack_index(&lang).ok_or_else(|| {
            AsrError::Inference(format!(
                "tinyasr has no pack for '{lang}' (have: {})",
                self.languages().join(", ")
            ))
        })?;
        let pack = &self.packs[k];
        let mut t = tinyasr::Transcription::new(&pack.models, &lang, self.beam)
            .map_err(AsrError::Inference)?;
        if let Some(p) = o.prompt.as_deref().filter(|p| !p.trim().is_empty()) {
            // spelling bias: names / brand words from the user's prompt (TinyASR context biasing)
            let phrases: Vec<&str> = p
                .split([',', '\n'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            t.set_context_phrases(&phrases, tinyasr::DEFAULT_CONTEXT_SCORE);
        }
        t.push(pcm);
        t.finish();
        let mut raw = vec![];
        for piece in t.by_ref() {
            raw.extend(piece);
        }
        Ok(Transcript {
            language: base(&lang).to_ascii_lowercase(),
            words: map_words(&raw),
            duration: vaakya_core::audio::duration_secs(pcm),
        })
    }

    fn detect_language(&self, pcm: &[f32], _threads: i32) -> Option<String> {
        let lid = self.lid.as_ref()?;
        let langs = self.languages();
        let cands: Vec<&str> = langs.iter().map(String::as_str).collect();
        lid.detect(pcm, &cands)
            .map(|(l, _p)| base(&l).to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, start: f32, end: f32, join: bool) -> tinyasr::Word {
        tinyasr::Word {
            text: text.into(),
            start,
            end,
            join,
        }
    }

    #[test]
    fn routes_language_to_its_pack() {
        let packs = vec![
            vec!["hi".to_string(), "hi-Deva".into(), "mr".into(), "ur".into()],
            vec!["ta".to_string(), "te".into(), "kn".into(), "ml".into()],
        ];
        assert_eq!(pack_for(&packs, "te"), Some(1));
        assert_eq!(pack_for(&packs, "HI"), Some(0));
        assert_eq!(pack_for(&packs, " ur "), Some(0));
        assert_eq!(pack_for(&packs, "ne"), None);
        assert_eq!(pack_for(&[vec!["uz-Cyrl".to_string()]], "uz"), Some(0));
    }

    #[test]
    fn maps_words_and_glues_joined_pieces() {
        let out = map_words(&[
            w("నమస్కారం,", 0.1, 0.6, false),
            w(" ", 0.6, 0.6, false),
            w("你", 1.0, 1.2, false),
            w("好", 1.2, 1.4, true),
            w("bad", 2.0, 1.9, false),
        ]);
        let texts: Vec<_> = out.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, ["నమస్కారం,", "你好", "bad"]);
        assert!((out[1].end - 1.4).abs() < 1e-6);
        assert!(out[2].end >= out[2].start, "end never before start");
    }

    #[test]
    fn base_code() {
        assert_eq!(base("hi-Deva"), "hi");
        assert_eq!(base("te"), "te");
    }

    #[test]
    fn drops_unopened_closing_quote_after_sentence_end() {
        let out = map_words(&[w("అని", 0.0, 0.3, false), w("పిలుస్తారు.'", 0.3, 0.9, false)]);
        assert_eq!(out[1].text, "పిలుస్తారు.");
        let kept = map_words(&[w("'hello", 0.0, 0.3, false), w("there.'", 0.3, 0.9, false)]);
        assert_eq!(kept[1].text, "there.'", "a quote that was opened stays");
        let apos = map_words(&[w("rock'n'roll", 0.0, 0.3, false)]);
        assert_eq!(apos[0].text, "rock'n'roll");
    }

    /// Real model test: set VAAKYA_TINYASR_DIR (unzipped packs + silero_vad.onnx [+ tinylid.bin]) and
    /// VAAKYA_TINYASR_WAV (16 kHz mono PCM16 WAV) and VAAKYA_TINYASR_LANG (e.g. "te"). Skips when unset.
    #[test]
    fn real_model_when_configured() {
        let (Ok(dir), Ok(wav), Ok(lang)) = (
            std::env::var("VAAKYA_TINYASR_DIR"),
            std::env::var("VAAKYA_TINYASR_WAV"),
            std::env::var("VAAKYA_TINYASR_LANG"),
        ) else {
            eprintln!("skip: VAAKYA_TINYASR_DIR / _WAV / _LANG not set");
            return;
        };
        let asr = TinyAsr::load_dir(Path::new(&dir), 2).expect("load packs");
        let (pcm, rate) = vaakya_core::audio::read_wav(Path::new(&wav)).expect("read wav");
        assert_eq!(rate, 16_000, "test wav must be 16 kHz");
        let dur = vaakya_core::audio::duration_secs(&pcm);
        let o = AsrOptions {
            language: Some(lang.clone()),
            ..Default::default()
        };
        let tr = asr.transcribe(&pcm, &o).expect("transcribe");
        assert!(!tr.words.is_empty(), "no words");
        let script = vaakya_core::translit::detect_script(&tr.text());
        let want = vaakya_core::translit::Lang::from_code(&lang).map(|l| l.script());
        if let Some(want) = want {
            assert_eq!(script, want, "wrong script: {}", tr.text());
        }
        let mut last = 0.0;
        for w in &tr.words {
            assert!(
                w.start >= last - 1e-3 && w.end >= w.start && w.end <= dur + 0.5,
                "bad times {w:?}"
            );
            last = w.start;
        }
        if asr.lid.is_some() {
            let auto = AsrOptions::default();
            let got = asr.detect_language(&pcm, 2);
            assert_eq!(got.as_deref(), Some(lang.as_str()), "auto-detect");
            assert!(asr.transcribe(&pcm, &auto).is_ok());
        }
        eprintln!("tinyasr {lang}: {}", tr.text());
    }
}
