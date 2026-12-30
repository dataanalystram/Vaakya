//! ElevenLabs: Scribe batch speech-to-text (`POST /v1/speech-to-text`,
//! multipart) and text-to-speech (`POST /v1/text-to-speech/{voice_id}`).

use crate::audio::{wav_bytes, SAMPLE_RATE};
use crate::http::{asr_timeout, Http, Multipart};
use crate::words::{base_lang, num, spread_words};
use crate::{
    default_asr_model, ProviderAsr, ProviderError, ProviderSpec, ProviderTranscript, Tts, TtsAudio,
};
use serde_json::{json, Value};
use std::time::Duration;
use vaakya_asr::AsrOptions;
use vaakya_core::{Transcript, Word};

/// Premade voice used when the user picked none (changeable in settings).
pub const DEFAULT_VOICE: &str = "21m00Tcm4TlvDq8ikWAM";

pub struct ElevenLabsAsr {
    spec: ProviderSpec,
}

impl ElevenLabsAsr {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

pub fn parse(v: &Value, duration: f64, fallback_lang: &str) -> ProviderTranscript {
    let mut words: Vec<Word> = v
        .get("words")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter(|w| w.get("type").and_then(Value::as_str).unwrap_or("word") == "word")
                .filter_map(|w| {
                    let t = w.get("text").and_then(Value::as_str)?.trim();
                    if t.is_empty() {
                        return None;
                    }
                    let mut x = Word::new(t, num(w.get("start")?)?, num(w.get("end")?)?);
                    if let Some(lp) = w.get("logprob").and_then(Value::as_f64) {
                        x.prob = lp.exp().clamp(0.0, 1.0) as f32;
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
                .map(iso3_to_1)
                .unwrap_or_else(|| fallback_lang.to_string()),
            words,
            duration,
        },
        needs_alignment,
        roman: false,
    }
}

/// Scribe reports ISO 639-3 ("hin", "eng"); map the common ones to 639-1.
fn iso3_to_1(c: &str) -> String {
    match c {
        "eng" => "en",
        "hin" => "hi",
        "tam" => "ta",
        "tel" => "te",
        "ben" => "bn",
        "mar" => "mr",
        "guj" => "gu",
        "kan" => "kn",
        "mal" => "ml",
        "pan" => "pa",
        "ori" => "or",
        "urd" => "ur",
        "spa" => "es",
        "fra" => "fr",
        "deu" => "de",
        "ara" => "ar",
        "por" => "pt",
        "jpn" => "ja",
        "cmn" | "zho" => "zh",
        "rus" => "ru",
        _ => return base_lang(c),
    }
    .to_string()
}

impl ProviderAsr for ElevenLabsAsr {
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
            .unwrap_or_else(|| default_asr_model("elevenlabs").to_string());
        let lang = opts.language.as_deref().map(base_lang).unwrap_or_default();
        let mut form = Multipart::new()
            .text("model_id", &model)
            .text("timestamps_granularity", "word")
            .text("tag_audio_events", "false")
            .file(
                "file",
                "audio.wav",
                "audio/wav",
                &wav_bytes(pcm, SAMPLE_RATE),
            );
        if !lang.is_empty() {
            form = form.text("language_code", &lang);
        }
        let r = http.post_form(
            &format!("{}/speech-to-text", self.spec.base()),
            &[("xi-api-key", self.spec.api_key.as_str())],
            form,
        )?;
        Ok(parse(&r.json(self.spec.label())?, dur, &lang))
    }
}

pub struct ElevenLabsTts {
    spec: ProviderSpec,
}

impl ElevenLabsTts {
    pub fn new(spec: ProviderSpec) -> Self {
        Self { spec }
    }
}

impl Tts for ElevenLabsTts {
    fn provider(&self) -> &str {
        self.spec.label()
    }
    fn synthesize(
        &self,
        text: &str,
        lang: &str,
        voice: Option<&str>,
    ) -> Result<TtsAudio, ProviderError> {
        let http = Http::new(self.spec.label(), Duration::from_secs(180));
        let voice = voice
            .or(self.spec.voice.as_deref())
            .unwrap_or(DEFAULT_VOICE);
        let mut body = json!({
            "text": text,
            "model_id": self.spec.model.clone().unwrap_or_else(|| "eleven_multilingual_v2".into()),
        });
        if !lang.is_empty() {
            body["language_code"] = json!(base_lang(lang));
        }
        let r = http.post_json(
            &format!(
                "{}/text-to-speech/{voice}?output_format=mp3_44100_128",
                self.spec.base()
            ),
            &[("xi-api-key", self.spec.api_key.as_str())],
            &body,
        )?;
        if r.body.is_empty() {
            return Err(ProviderError::parse(self.spec.label(), "empty audio"));
        }
        Ok(TtsAudio {
            bytes: r.body,
            mime: "audio/mpeg".into(),
        })
    }
}
