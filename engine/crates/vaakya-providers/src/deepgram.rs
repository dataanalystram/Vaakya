//! Deepgram pre-recorded `POST /v1/listen` (raw audio body, `Token` auth).

use crate::audio::{wav_bytes, SAMPLE_RATE};
use crate::http::{asr_timeout, Http};
use crate::words::{base_lang, num, spread_words};
use crate::{default_asr_model, ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript};
use serde_json::Value;
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

pub struct DeepgramAsr {
    spec: ProviderSpec,
}

impl DeepgramAsr {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

pub fn parse(v: &Value, duration: f64, fallback_lang: &str) -> Option<ProviderTranscript> {
    let ch = v.pointer("/results/channels/0")?;
    let alt = ch.pointer("/alternatives/0")?;
    let mut words: Vec<Word> = alt
        .get("words")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|w| {
                    let t = w
                        .get("punctuated_word")
                        .or_else(|| w.get("word"))
                        .and_then(Value::as_str)?;
                    let mut x = Word::new(t, num(w.get("start")?)?, num(w.get("end")?)?);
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
        if let Some(t) = alt.get("transcript").and_then(Value::as_str) {
            needs_alignment = !t.trim().is_empty();
            words = spread_words(t, 0.0, duration);
        }
    }
    let language = ch
        .get("detected_language")
        .and_then(Value::as_str)
        .map(base_lang)
        .unwrap_or_else(|| fallback_lang.to_string());
    Some(ProviderTranscript {
        transcript: Transcript {
            language,
            words,
            duration,
        },
        needs_alignment,
        roman: false,
    })
}

impl ProviderAsr for DeepgramAsr {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError> {
        if opts.translate {
            return Err(ProviderError::unsupported(
                self.spec.label(),
                "speech translation is not offered; route translate to a text model",
            ));
        }
        let dur = vaakya_core::audio::duration_secs(pcm);
        let http = Http::new(self.spec.label(), asr_timeout(dur));
        let model = self
            .spec
            .model
            .clone()
            .unwrap_or_else(|| default_asr_model("deepgram").to_string());
        let mut url = format!(
            "{}/listen?model={model}&smart_format=true&punctuate=true",
            self.spec.base()
        );
        let lang = opts.language.as_deref().map(base_lang).unwrap_or_default();
        if lang.is_empty() {
            url.push_str("&detect_language=true");
        } else {
            url.push_str(&format!("&language={lang}"));
        }
        let auth = format!("Token {}", self.spec.api_key);
        let r = http.post(
            &url,
            &[("authorization", auth.as_str())],
            "audio/wav",
            &wav_bytes(pcm, SAMPLE_RATE),
        )?;
        let v = r.json(self.spec.label())?;
        parse(&v, dur, &lang)
            .ok_or_else(|| ProviderError::parse(self.spec.label(), "no results.channels[0]"))
    }
}
