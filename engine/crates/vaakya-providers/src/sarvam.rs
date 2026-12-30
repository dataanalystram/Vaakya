//! Sarvam AI (Indian languages, `api-subscription-key` header):
//! speech-to-text (`/speech-to-text`, ≤30 s per sync call → 25 s chunks),
//! speech translation (`/speech-to-text-translate`), `/transliterate`,
//! `/translate`, `/text-to-speech`. Language codes are BCP-47 ("hi-IN").

use crate::audio::{b64_decode, wav_bytes, SAMPLE_RATE};
use crate::http::{Http, Multipart};
use crate::openai::chunked;
use crate::words::{base_lang, num, spread_words};
use crate::{
    default_asr_model, Llm, ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript,
    TextRequest, TextTask, Tts, TtsAudio,
};
use serde_json::{json, Value};
use std::time::Duration;
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

pub const MAX_CHUNK_S: f64 = 25.0;

/// "hi" → "hi-IN"; "unknown" for auto-detect.
pub fn bcp47(code: Option<&str>) -> String {
    match code.map(base_lang).as_deref() {
        None | Some("") => "unknown".into(),
        Some("en") => "en-IN".into(),
        Some(c) => format!("{c}-IN"),
    }
}

pub fn parse_stt(v: &Value, duration: f64, fallback_lang: &str) -> ProviderTranscript {
    let mut words: Vec<Word> = vec![];
    let mut needs_alignment = false;
    if let Some(ts) = v.get("timestamps").filter(|t| !t.is_null()) {
        let toks = ts.get("words").and_then(Value::as_array);
        let st = ts.get("start_time_seconds").and_then(Value::as_array);
        let en = ts.get("end_time_seconds").and_then(Value::as_array);
        if let (Some(toks), Some(st), Some(en)) = (toks, st, en) {
            for ((t, s), e) in toks.iter().zip(st).zip(en) {
                let (Some(t), Some(s), Some(e)) = (t.as_str(), num(s), num(e)) else {
                    continue;
                };
                // Sarvam may time phrases rather than single words.
                if t.split_whitespace().count() > 1 {
                    needs_alignment = true;
                    words.extend(spread_words(t, s, e));
                } else if !t.trim().is_empty() {
                    words.push(Word::new(t.trim(), s, e));
                }
            }
        }
    }
    if words.is_empty() {
        if let Some(t) = v.get("transcript").and_then(Value::as_str) {
            needs_alignment = !t.trim().is_empty();
            words = spread_words(t, 0.0, duration);
        }
    }
    ProviderTranscript {
        transcript: Transcript {
            language: v
                .get("language_code")
                .and_then(Value::as_str)
                .map(base_lang)
                .filter(|l| !l.is_empty() && l != "unknown")
                .unwrap_or_else(|| fallback_lang.to_string()),
            words,
            duration,
        },
        needs_alignment,
        roman: false,
    }
}

pub struct SarvamAsr {
    spec: ProviderSpec,
}

impl SarvamAsr {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }

    fn one(&self, pcm: &[f32], opts: &AsrOptions) -> Result<ProviderTranscript, ProviderError> {
        let p = self.spec.label();
        let dur = vaakya_core::audio::duration_secs(pcm);
        let http = Http::new(p, Duration::from_secs(120));
        let wav = wav_bytes(pcm, SAMPLE_RATE);
        let lang = opts.language.as_deref().map(base_lang).unwrap_or_default();
        let (path, form) = if opts.translate {
            let model = self
                .spec
                .model
                .clone()
                .filter(|m| m.starts_with("saaras"))
                .unwrap_or_else(|| "saaras:v2.5".into());
            (
                "speech-to-text-translate",
                Multipart::new()
                    .file("file", "audio.wav", "audio/wav", &wav)
                    .text("model", &model)
                    .text("with_timestamps", "true"),
            )
        } else {
            let model = self
                .spec
                .model
                .clone()
                .unwrap_or_else(|| default_asr_model("sarvam").to_string());
            (
                "speech-to-text",
                Multipart::new()
                    .file("file", "audio.wav", "audio/wav", &wav)
                    .text("model", &model)
                    .text("language_code", &bcp47(opts.language.as_deref()))
                    .text("with_timestamps", "true"),
            )
        };
        let v = http
            .post_form(
                &format!("{}/{path}", self.spec.base()),
                &[("api-subscription-key", self.spec.api_key.as_str())],
                form,
            )?
            .json(p)?;
        let mut t = parse_stt(&v, dur, &lang);
        if opts.translate {
            t.transcript.language = "en".into();
        }
        Ok(t)
    }
}

impl ProviderAsr for SarvamAsr {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError> {
        // Keep the detected language of the first chunk for the rest.
        let mut o = opts.clone();
        chunked(pcm, MAX_CHUNK_S, |c| {
            let r = self.one(c, &o)?;
            if o.language.is_none() && !r.transcript.language.is_empty() && !o.translate {
                o.language = Some(r.transcript.language.clone());
            }
            Ok(r)
        })
    }
}

/// Sarvam text APIs: transliterate and translate natively; polish through
/// its chat model (OpenAI-style `/v1/chat/completions`).
pub struct SarvamText {
    spec: ProviderSpec,
}

impl SarvamText {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }

    fn call(&self, path: &str, body: &Value, field: &str) -> Result<String, ProviderError> {
        let p = self.spec.label();
        let http = Http::new(p, Duration::from_secs(60));
        let v = http
            .post_json(
                &format!("{}/{path}", self.spec.base()),
                &[("api-subscription-key", self.spec.api_key.as_str())],
                body,
            )?
            .json(p)?;
        v.get(field)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::parse(p, format!("no {field}")))
    }
}

impl Llm for SarvamText {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError> {
        let p = self.spec.label();
        let http = Http::new(p, Duration::from_secs(180));
        let body = json!({
            "model": self.spec.model.clone().filter(|m| !m.contains(':')).unwrap_or_else(|| "sarvam-m".into()),
            "temperature": 0,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]
        });
        let v = http
            .post_json(
                &format!("{}/v1/chat/completions", self.spec.base()),
                &[("api-subscription-key", self.spec.api_key.as_str())],
                &body,
            )?
            .json(p)?;
        v.pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| ProviderError::parse(p, "no choices[0].message.content"))
    }

    fn run(&self, req: &TextRequest) -> Result<Vec<String>, ProviderError> {
        let src = bcp47(Some(req.source_lang));
        match req.task {
            TextTask::TransliterateRoman => req
                .lines
                .iter()
                .map(|l| {
                    if l.trim().is_empty() {
                        return Ok(String::new());
                    }
                    self.call(
                        "transliterate",
                        &json!({"input": l, "source_language_code": src, "target_language_code": "en-IN", "spoken_form": false}),
                        "transliterated_text",
                    )
                })
                .collect(),
            TextTask::Translate => {
                let tgt = bcp47(Some(req.target_lang.unwrap_or("en")));
                req.lines
                    .iter()
                    .map(|l| {
                        if l.trim().is_empty() {
                            return Ok(String::new());
                        }
                        self.call(
                            "translate",
                            &json!({"input": l, "source_language_code": src, "target_language_code": tgt, "model": "mayura:v1"}),
                            "translated_text",
                        )
                    })
                    .collect()
            }
            TextTask::Polish => {
                let (s, u) = crate::words::text_task_prompt(req);
                let out = self.complete(&s, &u)?;
                crate::words::parse_line_array(self.provider(), &out, req.lines.len())
            }
        }
    }
}

pub struct SarvamTts {
    spec: ProviderSpec,
}

impl SarvamTts {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

impl Tts for SarvamTts {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn synthesize(
        &self,
        text: &str,
        lang: &str,
        voice: Option<&str>,
    ) -> Result<TtsAudio, ProviderError> {
        let p = self.spec.label();
        let http = Http::new(p, Duration::from_secs(120));
        let mut body = json!({
            "text": text,
            "target_language_code": bcp47(Some(lang)),
            "model": self.spec.model.clone().unwrap_or_else(|| "bulbul:v2".into()),
        });
        if let Some(v) = voice.or(self.spec.voice.as_deref()) {
            body["speaker"] = json!(v);
        }
        let v = http
            .post_json(
                &format!("{}/text-to-speech", self.spec.base()),
                &[("api-subscription-key", self.spec.api_key.as_str())],
                &body,
            )?
            .json(p)?;
        let b64 = v
            .pointer("/audios/0")
            .and_then(Value::as_str)
            .ok_or_else(|| ProviderError::parse(p, "no audios[0]"))?;
        Ok(TtsAudio {
            bytes: b64_decode(b64).ok_or_else(|| ProviderError::parse(p, "bad base64 audio"))?,
            mime: "audio/wav".into(),
        })
    }
}
