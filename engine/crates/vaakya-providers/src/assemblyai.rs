//! AssemblyAI: `POST /v2/upload` → `POST /v2/transcript` → poll
//! `GET /v2/transcript/{id}` (times in milliseconds).

use crate::audio::{wav_bytes, SAMPLE_RATE};
use crate::http::{asr_timeout, Http};
use crate::words::{base_lang, num, spread_words};
use crate::{ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

pub struct AssemblyAiAsr {
    spec: ProviderSpec,
    poll: Duration,
}

impl AssemblyAiAsr {
    pub fn new(spec: ProviderSpec) -> Self {
        Self {
            spec,
            poll: Duration::from_secs(3),
        }
    }
    pub fn with_poll(mut self, poll: Duration) -> Self {
        self.poll = poll;
        self
    }
}

pub fn parse(v: &Value, duration: f64, fallback_lang: &str) -> ProviderTranscript {
    let mut words: Vec<Word> = v
        .get("words")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|w| {
                    let mut x = Word::new(
                        w.get("text").and_then(Value::as_str)?,
                        num(w.get("start")?)? / 1000.0,
                        num(w.get("end")?)? / 1000.0,
                    );
                    if let Some(c) = w.get("confidence").and_then(Value::as_f64) {
                        x.prob = c as f32;
                    }
                    Some(x)
                })
                .collect()
        })
        .unwrap_or_default();
    let mut needs_alignment = false;
    if words.is_empty() {
        if let Some(t) = v.get("text").and_then(Value::as_str) {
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
                .unwrap_or_else(|| fallback_lang.to_string()),
            words,
            duration,
        },
        needs_alignment,
        roman: false,
    }
}

impl ProviderAsr for AssemblyAiAsr {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError> {
        let p = self.spec.label();
        if opts.translate {
            return Err(ProviderError::unsupported(
                p,
                "speech translation is not offered; route translate to a text model",
            ));
        }
        let dur = vaakya_core::audio::duration_secs(pcm);
        let deadline = Instant::now() + asr_timeout(dur) * 3;
        let http = Http::new(p, Duration::from_secs(120));
        let base = self.spec.base();
        let key = self.spec.api_key.as_str();
        let up = http
            .post(
                &format!("{base}/upload"),
                &[("authorization", key)],
                "application/octet-stream",
                &wav_bytes(pcm, SAMPLE_RATE),
            )?
            .json(p)?;
        let audio_url = up
            .get("upload_url")
            .and_then(Value::as_str)
            .ok_or_else(|| ProviderError::parse(p, "no upload_url"))?;
        let lang = opts.language.as_deref().map(base_lang).unwrap_or_default();
        let mut body = json!({ "audio_url": audio_url, "punctuate": true, "format_text": true });
        if lang.is_empty() {
            body["language_detection"] = json!(true);
        } else {
            body["language_code"] = json!(lang);
        }
        if let Some(m) = &self.spec.model {
            body["speech_model"] = json!(m);
        }
        if let Some(pr) = &opts.prompt {
            body["word_boost"] = json!(pr.split_whitespace().take(100).collect::<Vec<_>>());
        }
        let job = http
            .post_json(
                &format!("{base}/transcript"),
                &[("authorization", key)],
                &body,
            )?
            .json(p)?;
        let id = job
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| ProviderError::parse(p, "no transcript id"))?
            .to_string();
        loop {
            let v = http
                .get(
                    &format!("{base}/transcript/{id}"),
                    &[("authorization", key)],
                )?
                .json(p)?;
            match v.get("status").and_then(Value::as_str) {
                Some("completed") => return Ok(parse(&v, dur, &lang)),
                Some("error") => {
                    return Err(ProviderError::Job {
                        provider: p.to_string(),
                        msg: v
                            .get("error")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown")
                            .to_string(),
                    })
                }
                _ => {}
            }
            if Instant::now() > deadline {
                return Err(ProviderError::Job {
                    provider: p.to_string(),
                    msg: format!("transcript {id} not finished in time"),
                });
            }
            std::thread::sleep(self.poll);
        }
    }
}
