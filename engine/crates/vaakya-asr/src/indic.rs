//! AI4Bharat IndicConformer-600M multilingual (MIT) via ONNX Runtime.
//!
//! Model directory layout (see models/indicconformer-600m/MODEL_CARD.md):
//! `encoder.int8.onnx` (or `encoder.onnx`), `ctc_decoder.onnx`, `vocab.json`,
//! `language_masks.json`; for RNNT decoding additionally `rnnt_decoder.onnx`,
//! `joint_enc.onnx`, `joint_pred.onnx`, `joint_pre_net.onnx`,
//! `joint_post_net_<lang>.onnx`.
//!
//! Pipeline: Rust mel frontend → encoder → CTC head (masked to the language's
//! 256 pieces + blank) → greedy CTC, or greedy RNNT with the language's joint
//! head. Words are timed from the CTC path; RNNT text is word-timed by CTC
//! Viterbi forced alignment (8× subsampling → 80 ms frames).

use crate::ctc::{self, BeamOptions, LogProbs};
use crate::features::{MelFrontend, N_MELS, SAMPLE_RATE};
use crate::lm::NgramLm;
use crate::routing::chunk_bounds;
use crate::{Asr, AsrError, AsrOptions};
use ort::session::builder::GraphOptimizationLevel;
use ort::session::Session;
use ort::value::Tensor;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use vaakya_core::{audio, Transcript, Word};

/// Seconds per encoder frame (10 ms hop × 8 subsampling).
pub const FRAME_SEC: f64 = 0.08;
const BLANK: usize = 256;
const RNNT_MAX_SYMBOLS: usize = 10;
const PRED_LAYERS: usize = 2;
const PRED_HIDDEN: usize = 640;
/// Longest audio fed to the encoder at once (attention memory grows with T²).
pub const MAX_CHUNK_SEC: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Decoding {
    #[default]
    Ctc,
    Rnnt,
}

struct Rnnt {
    decoder: Session,
    joint_enc: Session,
    joint_pred: Session,
    joint_pre: Session,
}

pub struct IndicConformerAsr {
    dir: PathBuf,
    encoder: Mutex<Session>,
    ctc: Mutex<Session>,
    rnnt: Option<Mutex<Rnnt>>,
    post_nets: Mutex<HashMap<String, Session>>,
    vocab: HashMap<String, Vec<String>>,
    /// lang → the 257 logit columns (256 pieces + shared blank) to keep.
    masks: HashMap<String, Vec<usize>>,
    frontend: MelFrontend,
    pub decoding: Decoding,
    threads: usize,
    /// CTC prefix beam search instead of greedy (CTC decoding only).
    pub beam: Option<BeamOptions>,
    /// Per-language word n-gram LMs used by the beam search.
    pub lms: HashMap<String, NgramLm>,
    /// Longest chunk fed to the encoder (seconds, ≤ `MAX_CHUNK_SEC`).
    pub max_chunk_s: f64,
}

fn err<E: std::fmt::Display>(e: E) -> AsrError {
    AsrError::Inference(e.to_string())
}

static ORT_INIT: OnceLock<Result<(), String>> = OnceLock::new();

/// Finds and loads libonnxruntime once: `ORT_DYLIB_PATH`, else
/// `<model dir>/libonnxruntime.so`, else `<model dir>/../onnxruntime/lib/libonnxruntime.so`.
pub fn init_runtime(model_dir: &Path) -> Result<(), AsrError> {
    ORT_INIT
        .get_or_init(|| {
            let cands = [
                std::env::var("ORT_DYLIB_PATH").ok().map(PathBuf::from),
                Some(model_dir.join("libonnxruntime.so")),
                Some(model_dir.join("../onnxruntime/lib/libonnxruntime.so")),
            ];
            let lib = cands
                .into_iter()
                .flatten()
                .find(|p| p.exists())
                .ok_or_else(|| "libonnxruntime.so not found (set ORT_DYLIB_PATH)".to_string())?;
            ort::init_from(lib.to_string_lossy())
                .with_name("vaakya-indic")
                .commit()
                .map(|_| ())
                .map_err(|e| format!("onnxruntime init: {e}"))
        })
        .clone()
        .map_err(AsrError::Model)
}

fn session(path: &Path, threads: usize) -> Result<Session, AsrError> {
    if !path.exists() {
        return Err(AsrError::Model(format!("missing {}", path.display())));
    }
    // Default: no weight pre-packing and no memory-pattern planning. Measured
    // on an 18 s FLEURS clip: peak RSS 746 MB vs 1258 MB, no speed loss
    // (ASR_INDIC_SUMMARY.md). VAAKYA_ORT_LOW_MEM=0 restores ORT's defaults.
    let low_mem = std::env::var("VAAKYA_ORT_LOW_MEM").map_or(true, |v| v != "0");
    Session::builder()
        .and_then(|b| b.with_optimization_level(GraphOptimizationLevel::Level3))
        .and_then(|b| {
            if low_mem {
                b.with_memory_pattern(false)
                    .and_then(|b| b.with_config_entry("session.disable_prepacking", "1"))
            } else {
                Ok(b)
            }
        })
        .and_then(|b| b.with_intra_threads(threads))
        .and_then(|b| b.with_inter_threads(1))
        .and_then(|b| b.commit_from_file(path))
        .map_err(|e| AsrError::Model(format!("{}: {e}", path.display())))
}

impl IndicConformerAsr {
    /// Loads from `dir`. RNNT components are optional; without them only CTC works.
    pub fn load(dir: &Path, decoding: Decoding, threads: usize) -> Result<Self, AsrError> {
        let threads = threads.max(1);
        if !dir.join("vocab.json").exists() {
            return Err(AsrError::Model(format!(
                "no IndicConformer model in {}",
                dir.display()
            )));
        }
        init_runtime(dir)?;
        let enc_path = ["encoder.int8.onnx", "encoder.onnx"]
            .iter()
            .map(|f| dir.join(f))
            .find(|p| p.exists())
            .ok_or_else(|| AsrError::Model(format!("no encoder in {}", dir.display())))?;
        let read = |f: &str| {
            std::fs::read_to_string(dir.join(f))
                .map_err(|e| AsrError::Model(format!("{}: {e}", dir.join(f).display())))
        };
        let vocab: HashMap<String, Vec<String>> = serde_json::from_str(&read("vocab.json")?)
            .map_err(|e| AsrError::Model(e.to_string()))?;
        let raw_masks: HashMap<String, Vec<bool>> =
            serde_json::from_str(&read("language_masks.json")?)
                .map_err(|e| AsrError::Model(e.to_string()))?;
        let masks = raw_masks
            .into_iter()
            .map(|(k, m)| {
                let cols: Vec<usize> = m
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| **b)
                    .map(|(i, _)| i)
                    .collect();
                (k, cols)
            })
            .collect();
        let rnnt = if decoding == Decoding::Rnnt {
            Some(Mutex::new(Rnnt {
                decoder: session(&dir.join("rnnt_decoder.onnx"), threads)?,
                joint_enc: session(&dir.join("joint_enc.onnx"), threads)?,
                joint_pred: session(&dir.join("joint_pred.onnx"), threads)?,
                joint_pre: session(&dir.join("joint_pre_net.onnx"), threads)?,
            }))
        } else {
            None
        };
        Ok(Self {
            dir: dir.to_path_buf(),
            encoder: Mutex::new(session(&enc_path, threads)?),
            ctc: Mutex::new(session(&dir.join("ctc_decoder.onnx"), threads)?),
            rnnt,
            post_nets: Mutex::new(HashMap::new()),
            vocab,
            masks,
            frontend: MelFrontend::new(),
            decoding,
            threads,
            beam: None,
            lms: HashMap::new(),
            max_chunk_s: MAX_CHUNK_SEC,
        })
    }

    /// Loads `<dir>/<lang>.txt` corpora (one sentence per line) as trigram
    /// LMs for every supported language that has one. Returns how many.
    pub fn load_lms(&mut self, dir: &Path) -> usize {
        let mut n = 0;
        let langs: Vec<String> = self.masks.keys().cloned().collect();
        for l in langs {
            if let Ok(txt) = std::fs::read_to_string(dir.join(format!("{l}.txt"))) {
                self.lms.insert(l, NgramLm::from_lines(txt.lines(), 3));
                n += 1;
            }
        }
        n
    }

    /// CTC log-probabilities (language-masked) per chunk with the chunk's
    /// start time; for offline decoder experiments.
    pub fn ctc_logprobs_chunks(
        &self,
        pcm: &[f32],
        lang: &str,
    ) -> Result<Vec<(LogProbs, f64)>, AsrError> {
        let mut out = vec![];
        for (s, e) in chunk_bounds(pcm, SAMPLE_RATE, self.max_chunk_s.min(MAX_CHUNK_SEC), 10.0) {
            let (enc, d, t) = self.encode(&pcm[s..e])?;
            if t > 0 {
                out.push((
                    self.ctc_logprobs(&enc, d, t, lang)?,
                    s as f64 / SAMPLE_RATE as f64,
                ));
            }
        }
        Ok(out)
    }

    /// Decodes CTC log-probs into timed words with this instance's settings
    /// (greedy, or beam search + LM when `beam` is set).
    pub fn decode_ctc(&self, lp: &LogProbs, lang: &str, offset: f64) -> Vec<Word> {
        let vocab = &self.vocab[lang];
        let spans = match &self.beam {
            Some(b) => {
                let toks = ctc::beam_search(lp, BLANK, vocab, self.lms.get(lang), b);
                ctc::force_align(lp, &toks, BLANK).unwrap_or_else(|| spread(&toks, lp.frames))
            }
            None => ctc::greedy(lp, BLANK),
        };
        ctc::spans_to_words(&spans, vocab, FRAME_SEC, offset)
    }

    pub fn supports(&self, lang: &str) -> bool {
        self.masks.contains_key(lang) && self.vocab.contains_key(lang)
    }

    /// Encoder output `[1, 1024, T]` flattened, plus T.
    fn encode(&self, pcm: &[f32]) -> Result<(Vec<f32>, usize, usize), AsrError> {
        let f = self.frontend.compute(pcm);
        let feats = Tensor::from_array(([1usize, N_MELS, f.frames], f.data)).map_err(err)?;
        let len = Tensor::from_array(([1usize], vec![f.frames as i64])).map_err(err)?;
        let mut enc = self.encoder.lock().map_err(err)?;
        let out = enc
            .run(ort::inputs!["audio_signal" => feats, "length" => len])
            .map_err(err)?;
        let (shape, data) = out["outputs"].try_extract_tensor::<f32>().map_err(err)?;
        let (_, lens) = out["encoded_lengths"]
            .try_extract_tensor::<i64>()
            .map_err(err)?;
        let d = shape[1] as usize;
        let t = shape[2] as usize;
        let valid = lens
            .first()
            .map(|&l| (l.max(0) as usize).min(t))
            .unwrap_or(t);
        let v = data.to_vec();
        if valid == t {
            Ok((v, d, t))
        } else {
            Ok((slice_t(&v, d, t, valid), d, valid))
        }
    }

    fn ctc_logprobs(
        &self,
        enc: &[f32],
        d: usize,
        t: usize,
        lang: &str,
    ) -> Result<LogProbs, AsrError> {
        let x = Tensor::from_array(([1usize, d, t], enc.to_vec())).map_err(err)?;
        let mut s = self.ctc.lock().map_err(err)?;
        let out = s.run(ort::inputs!["encoder_output" => x]).map_err(err)?;
        let (shape, data) = out["logprobs"].try_extract_tensor::<f32>().map_err(err)?;
        let (frames, v) = (shape[1] as usize, shape[2] as usize);
        let cols = &self.masks[lang];
        let mut masked = Vec::with_capacity(frames * cols.len());
        for f in 0..frames {
            let row = &data[f * v..(f + 1) * v];
            masked.extend(cols.iter().map(|&c| row[c]));
        }
        Ok(LogProbs::from_logits(masked, frames, cols.len()))
    }

    fn post_net_run(&self, lang: &str, input: Tensor<f32>) -> Result<usize, AsrError> {
        let mut nets = self.post_nets.lock().map_err(err)?;
        if !nets.contains_key(lang) {
            let s = session(
                &self.dir.join(format!("joint_post_net_{lang}.onnx")),
                self.threads,
            )?;
            nets.insert(lang.to_string(), s);
        }
        let s = nets.get_mut(lang).expect("inserted");
        let out = s.run(ort::inputs!["input" => input]).map_err(err)?;
        let (_, logits) = out["output"].try_extract_tensor::<f32>().map_err(err)?;
        Ok(logits
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(k, _)| k)
            .unwrap_or(BLANK))
    }

    /// Greedy RNNT (mirrors AI4Bharat's reference `_rnnt_decode`).
    fn rnnt_tokens(
        &self,
        enc: &[f32],
        d: usize,
        t: usize,
        lang: &str,
    ) -> Result<Vec<usize>, AsrError> {
        let rn = self
            .rnnt
            .as_ref()
            .ok_or_else(|| AsrError::Model("RNNT not loaded".into()))?;
        let mut rn = rn.lock().map_err(err)?;
        // [1, d, t] → [1, t, d]
        let mut tr = vec![0f32; d * t];
        for c in 0..d {
            for f in 0..t {
                tr[f * d + c] = enc[c * t + f];
            }
        }
        let je = {
            let x = Tensor::from_array(([1usize, t, d], tr)).map_err(err)?;
            let out = rn.joint_enc.run(ort::inputs!["input" => x]).map_err(err)?;
            let (shape, data) = out["output"].try_extract_tensor::<f32>().map_err(err)?;
            debug_assert_eq!(shape[2] as usize, PRED_HIDDEN);
            data.to_vec()
        };
        let h = PRED_HIDDEN;
        let mut hyp: Vec<usize> = vec![BLANK]; // SOS == blank id (256)
        let zeros = vec![0f32; PRED_LAYERS * h];
        let mut state = (zeros.clone(), zeros);
        for f in 0..t {
            let fv = &je[f * h..(f + 1) * h];
            for _ in 0..RNNT_MAX_SYMBOLS {
                let last = *hyp.last().unwrap_or(&BLANK) as i32;
                let (g, s0, s1) = {
                    let out = rn
                        .decoder
                        .run(ort::inputs![
                            "targets" => Tensor::from_array(([1usize, 1], vec![last])).map_err(err)?,
                            "target_length" => Tensor::from_array(([1usize], vec![1i32])).map_err(err)?,
                            "states.1" => Tensor::from_array(([PRED_LAYERS, 1, h], state.0.clone())).map_err(err)?,
                            "onnx::Slice_3" => Tensor::from_array(([PRED_LAYERS, 1, h], state.1.clone())).map_err(err)?
                        ])
                        .map_err(err)?;
                    let (_, g) = out["outputs"].try_extract_tensor::<f32>().map_err(err)?; // [1, 640, 1]
                    let (_, s0) = out["states"].try_extract_tensor::<f32>().map_err(err)?;
                    let (_, s1) = out["162"].try_extract_tensor::<f32>().map_err(err)?;
                    (g.to_vec(), s0.to_vec(), s1.to_vec())
                };
                let gp = {
                    let x = Tensor::from_array(([1usize, 1, h], g)).map_err(err)?;
                    let out = rn.joint_pred.run(ort::inputs!["input" => x]).map_err(err)?;
                    let (_, d) = out["output"].try_extract_tensor::<f32>().map_err(err)?;
                    d.to_vec()
                };
                let sum: Vec<f32> = fv.iter().zip(&gp).map(|(a, b)| a + b).collect();
                let pre = {
                    let x = Tensor::from_array(([1usize, 1, h], sum)).map_err(err)?;
                    let out = rn.joint_pre.run(ort::inputs!["input" => x]).map_err(err)?;
                    let (_, d) = out["output"].try_extract_tensor::<f32>().map_err(err)?;
                    d.to_vec()
                };
                let k = self.post_net_run(
                    lang,
                    Tensor::from_array(([1usize, 1, h], pre)).map_err(err)?,
                )?;
                if k == BLANK {
                    break;
                }
                hyp.push(k);
                state = (s0, s1);
            }
        }
        Ok(hyp.into_iter().skip(1).collect())
    }

    fn transcribe_chunk(
        &self,
        pcm: &[f32],
        lang: &str,
        offset: f64,
    ) -> Result<Vec<Word>, AsrError> {
        let (enc, d, t) = self.encode(pcm)?;
        if t == 0 {
            return Ok(vec![]);
        }
        let lp = self.ctc_logprobs(&enc, d, t, lang)?;
        let vocab = &self.vocab[lang];
        let rnnt_ok = self.decoding == Decoding::Rnnt
            && self
                .dir
                .join(format!("joint_post_net_{lang}.onnx"))
                .exists();
        if !rnnt_ok {
            // CTC, or RNNT requested but this language's joint head is absent
            return Ok(self.decode_ctc(&lp, lang, offset));
        }
        let toks = self.rnnt_tokens(&enc, d, t, lang)?;
        // word timings from CTC forced alignment of the RNNT text;
        // fall back to evenly spread tokens if it cannot be aligned.
        let spans = ctc::force_align(&lp, &toks, BLANK).unwrap_or_else(|| spread(&toks, lp.frames));
        Ok(ctc::spans_to_words(&spans, vocab, FRAME_SEC, offset))
    }
}

fn slice_t(v: &[f32], d: usize, t: usize, tv: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(d * tv);
    for c in 0..d {
        out.extend_from_slice(&v[c * t..c * t + tv]);
    }
    out
}

fn spread(toks: &[usize], frames: usize) -> Vec<ctc::TokenSpan> {
    let n = toks.len().max(1);
    toks.iter()
        .enumerate()
        .map(|(i, &id)| ctc::TokenSpan {
            id,
            start: i * frames / n,
            end: ((i + 1) * frames / n).max(i * frames / n + 1),
            prob: 0.5,
        })
        .collect()
}

impl Asr for IndicConformerAsr {
    fn name(&self) -> &str {
        match self.decoding {
            Decoding::Ctc => "indicconformer-600m-ctc",
            Decoding::Rnnt => "indicconformer-600m-rnnt",
        }
    }

    fn transcribe(&self, pcm: &[f32], o: &AsrOptions) -> Result<Transcript, AsrError> {
        let lang = o
            .language
            .as_deref()
            .ok_or_else(|| AsrError::Inference("IndicConformer needs a language".into()))?;
        if o.translate {
            return Err(AsrError::Inference(
                "IndicConformer cannot translate".into(),
            ));
        }
        if !self.supports(lang) {
            return Err(AsrError::Inference(format!(
                "language '{lang}' not supported"
            )));
        }
        let mut words = vec![];
        let max_s = self.max_chunk_s.clamp(5.0, MAX_CHUNK_SEC);
        for (s, e) in chunk_bounds(pcm, SAMPLE_RATE, max_s, (max_s / 3.0).min(10.0)) {
            let off = s as f64 / SAMPLE_RATE as f64;
            words.extend(self.transcribe_chunk(&pcm[s..e], lang, off)?);
        }
        let dur = audio::duration_secs(pcm);
        for w in &mut words {
            w.text = crate::postproc::normalise_native(&w.text);
            w.end = w.end.min(dur);
            w.start = w.start.min(w.end);
        }
        Ok(Transcript {
            language: lang.to_string(),
            words,
            duration: dur,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model_dir() -> PathBuf {
        std::env::var("VAAKYA_INDIC_MODEL_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../models/indicconformer-600m")
            })
    }

    #[test]
    fn missing_model_dir_is_an_error() {
        assert!(matches!(
            IndicConformerAsr::load(Path::new("/nope"), Decoding::Ctc, 1),
            Err(AsrError::Model(_))
        ));
    }

    #[test]
    fn slice_and_spread_helpers() {
        // d=2, t=3 → keep 2 frames
        assert_eq!(
            slice_t(&[1., 2., 3., 4., 5., 6.], 2, 3, 2),
            vec![1., 2., 4., 5.]
        );
        let s = spread(&[7, 8], 10);
        assert_eq!((s[0].start, s[0].end, s[1].start, s[1].end), (0, 5, 5, 10));
    }

    /// Rust mel frontend vs the independent NeMo ONNX preprocessor export
    /// (`nemo128.onnx`), when present. Skipped otherwise.
    #[test]
    fn mel_frontend_matches_nemo_onnx_export_when_present() {
        let dir = model_dir();
        let p = dir.join("nemo128.onnx");
        if !p.exists() || init_runtime(&dir).is_err() {
            eprintln!("skip: nemo128.onnx or onnxruntime absent");
            return;
        }
        let pcm: Vec<f32> = (0..16_000 * 3)
            .map(|i| {
                let t = i as f32 / 16_000.0;
                0.3 * (2.0 * std::f32::consts::PI * 440.0 * t).sin()
                    + 0.1 * (2.0 * std::f32::consts::PI * 1234.0 * t).sin() * (t * 3.0).cos()
            })
            .collect();
        let ours = MelFrontend::new().compute(&pcm);
        let mut s = session(&p, 1).unwrap();
        let out = s
            .run(ort::inputs![
                "waveforms" => Tensor::from_array(([1usize, pcm.len()], pcm.clone())).unwrap(),
                "waveforms_lens" => Tensor::from_array(([1usize], vec![pcm.len() as i64])).unwrap()
            ])
            .unwrap();
        let (shape, theirs) = out["features"].try_extract_tensor::<f32>().unwrap();
        let t = shape[2] as usize;
        assert_eq!(t, ours.frames);
        let mut maxd = 0f32;
        for m in 0..N_MELS {
            for f in 0..t {
                maxd = maxd.max((ours.data[m * t + f] - theirs[m * t + f]).abs());
            }
        }
        assert!(maxd < 1e-3, "max |diff| {maxd}");
    }

    /// Real-model smoke test; skipped (passes) when the 650 MB model is absent.
    /// Opt in with VAAKYA_INDIC_E2E=1 (loading takes ~15 s and 1.4 GB RAM).
    #[test]
    fn real_model_transcribes_in_native_script_when_present() {
        if std::env::var("VAAKYA_INDIC_E2E").is_err() || !model_dir().join("vocab.json").exists() {
            eprintln!("skip: set VAAKYA_INDIC_E2E=1 with the model present");
            return;
        }
        let asr = IndicConformerAsr::load(&model_dir(), Decoding::Ctc, 2).unwrap();
        // 1 s of a 220 Hz tone: must not crash, any output must be Devanagari
        let pcm: Vec<f32> = (0..16_000)
            .map(|i| (i as f32 * 0.0864).sin() * 0.1)
            .collect();
        let tr = asr
            .transcribe(
                &pcm,
                &AsrOptions {
                    language: Some("hi".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(crate::routing::script_ok(
            &tr.text(),
            vaakya_core::translit::Lang::Hi
        ));
    }
}
