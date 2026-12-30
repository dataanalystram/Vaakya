//! Google Gemini API (`POST /v1beta/models/{model}:generateContent`,
//! `x-goog-api-key`). Transcription sends inline WAV and asks for JSON words.
//! Word times written by a generative model are treated as estimates
//! (`needs_alignment = true`) so the aligner tightens them.

use crate::audio::{b64_encode, wav_bytes, SAMPLE_RATE};
use crate::http::{asr_timeout, Http};
use crate::openai::chunked;
use crate::words::{base_lang, lang_name, num, spread_words};
use crate::{default_asr_model, Llm, ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript};
use serde_json::{json, Value};
use std::time::Duration;
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

/// Inline request limit is 20 MB → ≤8 min of 16 kHz WAV (+base64) per call.
pub const MAX_CHUNK_S: f64 = 480.0;

fn answer_text(p: &str, v: &Value) -> Result<String, ProviderError> {
    let parts = v
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            let why = v
                .pointer("/promptFeedback/blockReason")
                .and_then(Value::as_str)
                .unwrap_or("no candidates");
            ProviderError::parse(p, why)
        })?;
    Ok(parts
        .iter()
        .filter_map(|x| x.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join(""))
}

fn strip_fences(s: &str) -> &str {
    let s = s.trim();
    let s = s
        .strip_prefix("```json")
        .or_else(|| s.strip_prefix("```"))
        .unwrap_or(s);
    s.strip_suffix("```").unwrap_or(s).trim()
}

pub struct GeminiAsr {
    spec: ProviderSpec,
}

impl GeminiAsr {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }

    fn one(&self, pcm: &[f32], opts: &AsrOptions) -> Result<ProviderTranscript, ProviderError> {
        let p = self.spec.label();
        let dur = vaakya_core::audio::duration_secs(pcm);
        let http = Http::new(p, asr_timeout(dur));
        let model = self
            .spec
            .model
            .clone()
            .unwrap_or_else(|| default_asr_model("gemini").to_string());
        let lang = opts.language.as_deref().map(base_lang).unwrap_or_default();
        let mut ask = String::from(
            "Transcribe this audio verbatim for video captions. Answer ONLY with JSON: {\"language\":\"<ISO 639-1>\",\"words\":[{\"text\":\"..\",\"start\":<seconds>,\"end\":<seconds>}]}. ",
        );
        if opts.translate {
            ask.push_str("Translate the speech into English words instead of transcribing. ");
        } else if opts.roman {
            ask.push_str("Write the words in Roman (Latin) script the way people type them in chats (e.g. Hinglish); do not translate. ");
        } else if !lang.is_empty() {
            ask.push_str(&format!(
                "The speech is in {}; use its native script. ",
                lang_name(&lang)
            ));
        }
        if let Some(pr) = &opts.prompt {
            ask.push_str(&format!("Vocabulary hints: {pr}"));
        }
        let body = json!({
            "contents": [{"parts": [
                {"inline_data": {"mime_type": "audio/wav", "data": b64_encode(&wav_bytes(pcm, SAMPLE_RATE))}},
                {"text": ask}
            ]}],
            "generationConfig": {"temperature": 0, "responseMimeType": "application/json"}
        });
        let v = http
            .post_json(
                &format!("{}/models/{model}:generateContent", self.spec.base()),
                &[("x-goog-api-key", self.spec.api_key.as_str())],
                &body,
            )?
            .json(p)?;
        let text = answer_text(p, &v)?;
        let j: Value = serde_json::from_str(strip_fences(&text))
            .map_err(|e| ProviderError::parse(p, format!("transcript JSON: {e}")))?;
        let mut words: Vec<Word> = j
            .get("words")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|w| {
                        let t = w.get("text").and_then(Value::as_str)?.trim();
                        if t.is_empty() {
                            return None;
                        }
                        let s = num(w.get("start")?)?.clamp(0.0, dur);
                        let e = num(w.get("end")?)?.clamp(s, dur);
                        Some(Word::new(t, s, e))
                    })
                    .collect()
            })
            .unwrap_or_default();
        if words.is_empty() {
            if let Some(t) = j.get("text").and_then(Value::as_str) {
                words = spread_words(t, 0.0, dur);
            }
        }
        let language = if opts.translate {
            "en".to_string()
        } else {
            j.get("language")
                .and_then(Value::as_str)
                .map(base_lang)
                .filter(|l| !l.is_empty())
                .unwrap_or(lang)
        };
        Ok(ProviderTranscript {
            transcript: Transcript {
                language,
                words,
                duration: dur,
            },
            needs_alignment: true,
            roman: opts.roman && !opts.translate,
        })
    }
}

impl ProviderAsr for GeminiAsr {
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

pub struct GeminiChat {
    spec: ProviderSpec,
}

impl GeminiChat {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

impl Llm for GeminiChat {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError> {
        let p = self.spec.label();
        let http = Http::new(p, Duration::from_secs(180));
        let model = self
            .spec
            .model
            .clone()
            .unwrap_or_else(|| "gemini-2.5-flash".into());
        let body = json!({
            "systemInstruction": {"parts": [{"text": system}]},
            "contents": [{"role": "user", "parts": [{"text": user}]}],
            "generationConfig": {"temperature": 0}
        });
        let v = http
            .post_json(
                &format!("{}/models/{model}:generateContent", self.spec.base()),
                &[("x-goog-api-key", self.spec.api_key.as_str())],
                &body,
            )?
            .json(p)?;
        answer_text(p, &v)
    }
}
