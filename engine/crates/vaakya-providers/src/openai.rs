//! OpenAI-compatible APIs: OpenAI, Groq, OpenRouter, Ollama, LM Studio, vLLM,
//! LocalAI… (`/audio/transcriptions`, `/chat/completions`, `/audio/speech`)
//! and the whisper.cpp example server (`/inference`, same verbose_json shape).

use crate::audio::{wav_bytes, SAMPLE_RATE};
use crate::http::{asr_timeout, Http, Multipart};
use crate::words::{base_lang, num, spread_words};
use crate::{
    default_asr_model, Llm, ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript, Tts,
    TtsAudio,
};
use serde_json::{json, Value};
use std::time::Duration;
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

/// OpenAI/Groq per-file limit is 25 MB → cut long audio into ≤10 min chunks
/// (16 kHz 16-bit WAV ≈ 1.9 MB/min).
pub const MAX_CHUNK_S: f64 = 600.0;

pub(crate) fn bearer(key: &str) -> Vec<(&'static str, String)> {
    if key.is_empty() {
        vec![]
    } else {
        vec![("authorization", format!("Bearer {key}"))]
    }
}

pub(crate) fn hdrs<'a>(v: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    v.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

/// Splits long audio, runs `f` on each chunk and merges with time offsets.
pub(crate) fn chunked(
    pcm: &[f32],
    max_s: f64,
    mut f: impl FnMut(&[f32]) -> Result<ProviderTranscript, ProviderError>,
) -> Result<ProviderTranscript, ProviderError> {
    let sr = SAMPLE_RATE as usize;
    let bounds = if pcm.len() as f64 / sr as f64 <= max_s {
        vec![(0, pcm.len())]
    } else {
        vaakya_asr::routing::chunk_bounds(pcm, sr, max_s, (max_s * 0.1).min(5.0))
    };
    let mut out = ProviderTranscript {
        transcript: Transcript {
            language: String::new(),
            words: vec![],
            duration: vaakya_core::audio::duration_secs(pcm),
        },
        needs_alignment: false,
        roman: false,
    };
    for (s, e) in bounds {
        let off = s as f64 / sr as f64;
        let r = f(&pcm[s..e])?;
        if out.transcript.language.is_empty() {
            out.transcript.language = r.transcript.language.clone();
        }
        out.needs_alignment |= r.needs_alignment;
        out.roman |= r.roman;
        out.transcript
            .words
            .extend(r.transcript.words.into_iter().map(|mut w| {
                w.start += off;
                w.end += off;
                w
            }));
    }
    Ok(out)
}

/// Parses OpenAI `verbose_json` (also Groq and whisper.cpp server).
pub fn parse_verbose_json(v: &Value, duration: f64, fallback_lang: &str) -> ProviderTranscript {
    let word = |w: &Value| -> Option<Word> {
        let text = w
            .get("word")
            .or_else(|| w.get("text"))
            .and_then(Value::as_str)?
            .trim();
        if text.is_empty() {
            return None;
        }
        let mut out = Word::new(text, num(w.get("start")?)?, num(w.get("end")?)?);
        if let Some(p) = w.get("probability").and_then(Value::as_f64) {
            out.prob = p as f32;
        }
        Some(out)
    };
    let mut words: Vec<Word> = v
        .get("words")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(word).collect())
        .unwrap_or_default();
    let mut needs_alignment = false;
    if words.is_empty() {
        if let Some(segs) = v.get("segments").and_then(Value::as_array) {
            for s in segs {
                let seg_words: Vec<Word> = s
                    .get("words")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(word).collect())
                    .unwrap_or_default();
                if !seg_words.is_empty() {
                    words.extend(seg_words);
                } else if let (Some(t), Some(a), Some(b)) = (
                    s.get("text").and_then(Value::as_str),
                    s.get("start").and_then(num),
                    s.get("end").and_then(num),
                ) {
                    needs_alignment = true;
                    words.extend(spread_words(t, a, b));
                }
            }
        }
    }
    if words.is_empty() {
        if let Some(t) = v.get("text").and_then(Value::as_str) {
            if !t.trim().is_empty() {
                needs_alignment = true;
                words = spread_words(t, 0.0, duration);
            }
        }
    }
    let language = v
        .get("language")
        .and_then(Value::as_str)
        .map(base_lang)
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| fallback_lang.to_string());
    ProviderTranscript {
        transcript: Transcript {
            language,
            words,
            duration,
        },
        needs_alignment,
        roman: false,
    }
}

pub struct OpenAiAsr {
    spec: ProviderSpec,
    whisper_cpp: bool,
}

impl OpenAiAsr {
    pub fn new(spec: ProviderSpec, whisper_cpp: bool) -> Self {
        Self { spec, whisper_cpp }
    }

    fn one(&self, pcm: &[f32], opts: &AsrOptions) -> Result<ProviderTranscript, ProviderError> {
        let dur = vaakya_core::audio::duration_secs(pcm);
        let http = Http::new(self.spec.label(), asr_timeout(dur));
        let base = self.spec.base();
        let wav = wav_bytes(pcm, SAMPLE_RATE);
        let mut form = Multipart::new()
            .file("file", "audio.wav", "audio/wav", &wav)
            .text("response_format", "verbose_json")
            .text("temperature", "0");
        let url = if self.whisper_cpp {
            if opts.translate {
                form = form.text("translate", "true");
            }
            form = form.text("language", opts.language.as_deref().unwrap_or("auto"));
            format!("{base}/inference")
        } else {
            let model = self
                .spec
                .model
                .clone()
                .unwrap_or_else(|| default_asr_model(&self.spec.kind).to_string());
            form = form.text("model", &model);
            if !opts.translate {
                form = form
                    .text("timestamp_granularities[]", "word")
                    .text("timestamp_granularities[]", "segment");
                if let Some(l) = &opts.language {
                    form = form.text("language", &base_lang(l));
                }
            }
            if opts.translate {
                format!("{base}/audio/translations")
            } else {
                format!("{base}/audio/transcriptions")
            }
        };
        if let Some(p) = &opts.prompt {
            form = form.text("prompt", p);
        }
        let h = bearer(&self.spec.api_key);
        let r = http.post_form(&url, &hdrs(&h), form)?;
        let v = r.json(self.spec.label())?;
        let lang = if opts.translate {
            "en".to_string()
        } else {
            opts.language.as_deref().map(base_lang).unwrap_or_default()
        };
        let mut t = parse_verbose_json(&v, dur, &lang);
        if opts.translate {
            t.transcript.language = "en".into();
        }
        Ok(t)
    }
}

impl ProviderAsr for OpenAiAsr {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError> {
        chunked(pcm, MAX_CHUNK_S, |c| self.one(c, opts))
    }
}

fn default_chat_model(kind: &str) -> &'static str {
    match kind {
        "openai" => "gpt-4o-mini",
        "groq" => "llama-3.3-70b-versatile",
        "openrouter" => "openrouter/auto",
        "ollama" | "ollama_local" => "llama3.2",
        _ => "local-model",
    }
}

pub struct OpenAiChat {
    spec: ProviderSpec,
}

impl OpenAiChat {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

impl Llm for OpenAiChat {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError> {
        let http = Http::new(self.spec.label(), Duration::from_secs(180));
        let model = self
            .spec
            .model
            .clone()
            .unwrap_or_else(|| default_chat_model(&self.spec.kind).to_string());
        let body = json!({
            "model": model,
            "temperature": 0,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ]
        });
        let h = bearer(&self.spec.api_key);
        let v = http
            .post_json(
                &format!("{}/chat/completions", self.spec.base()),
                &hdrs(&h),
                &body,
            )?
            .json(self.spec.label())?;
        v.pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::parse(self.spec.label(), "no choices[0].message.content"))
    }
}

pub struct OpenAiTts {
    spec: ProviderSpec,
}

impl OpenAiTts {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

impl Tts for OpenAiTts {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn synthesize(
        &self,
        text: &str,
        _lang: &str,
        voice: Option<&str>,
    ) -> Result<TtsAudio, ProviderError> {
        let http = Http::new(self.spec.label(), Duration::from_secs(180));
        let body = json!({
            "model": self.spec.model.clone().unwrap_or_else(|| "gpt-4o-mini-tts".into()),
            "input": text,
            "voice": voice.or(self.spec.voice.as_deref()).unwrap_or("alloy"),
            "response_format": "mp3",
        });
        let h = bearer(&self.spec.api_key);
        let r = http.post_json(
            &format!("{}/audio/speech", self.spec.base()),
            &hdrs(&h),
            &body,
        )?;
        if r.body.is_empty() {
            return Err(ProviderError::parse(self.spec.label(), "empty audio"));
        }
        Ok(TtsAudio {
            mime: if r.content_type.is_empty() {
                "audio/mpeg".into()
            } else {
                r.content_type
            },
            bytes: r.body,
        })
    }
}
