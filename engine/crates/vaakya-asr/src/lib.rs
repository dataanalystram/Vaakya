//! ASR provider abstraction. Backends: local whisper.cpp through `whisper-rs`
//! (feature `whisper`, default) and AI4Bharat IndicConformer-600M through ONNX
//! Runtime (feature `indic-onnx`). `RoutedAsr` sends Indic languages to the
//! Indic backend and everything else to Whisper, with a script guard. Hosted
//! providers are key-gated adapters; none are implemented or called (no keys).

use serde::{Deserialize, Serialize};
use vaakya_core::{Transcript, Word};

#[derive(Debug, thiserror::Error)]
pub enum AsrError {
    #[error("model: {0}")]
    Model(String),
    #[error("inference: {0}")]
    Inference(String),
    #[error("provider '{0}' is not enabled (no key configured)")]
    Disabled(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AsrOptions {
    /// ISO 639-1 code, or None for auto-detect.
    pub language: Option<String>,
    /// Translate to English instead of transcribing.
    pub translate: bool,
    pub threads: i32,
    /// Optional prompt to bias spelling/vocabulary.
    pub prompt: Option<String>,
    /// Caller wants Roman-script (e.g. Hinglish) captions. `RoutedAsr` then
    /// prefers a backend that writes Roman directly where one is configured
    /// for the language; otherwise output stays native and the caller
    /// transliterates.
    pub roman: bool,
}

impl Default for AsrOptions {
    fn default() -> Self {
        Self {
            language: None,
            translate: false,
            threads: 2,
            prompt: None,
            roman: false,
        }
    }
}

/// Anything that turns 16 kHz mono PCM into word-timed text.
pub trait Asr: Send + Sync {
    fn name(&self) -> &str;
    fn transcribe(&self, pcm: &[f32], opts: &AsrOptions) -> Result<Transcript, AsrError>;
    /// Spoken-language guess (ISO 639-1) without a full transcription, if the
    /// backend can do it cheaply. Used by `RoutedAsr` for auto-detect.
    fn detect_language(&self, _pcm: &[f32], _threads: i32) -> Option<String> {
        None
    }
}

/// Placeholder for hosted adapters: always refuses unless a key is present,
/// and Stage A never configures one. Kept so the server can list providers.
pub struct KeyGated {
    pub provider: String,
}

impl Asr for KeyGated {
    fn name(&self) -> &str {
        &self.provider
    }
    fn transcribe(&self, _pcm: &[f32], _o: &AsrOptions) -> Result<Transcript, AsrError> {
        Err(AsrError::Disabled(self.provider.clone()))
    }
}

/// Deterministic fake for tests of code that sits above ASR.
pub struct FakeAsr {
    pub words: Vec<Word>,
    pub language: String,
}

impl Asr for FakeAsr {
    fn name(&self) -> &str {
        "fake"
    }
    fn transcribe(&self, pcm: &[f32], _o: &AsrOptions) -> Result<Transcript, AsrError> {
        Ok(Transcript {
            language: self.language.clone(),
            words: self.words.clone(),
            duration: vaakya_core::audio::duration_secs(pcm),
        })
    }
}

pub mod ctc;
pub mod features;
pub mod lm;
pub mod postproc;
pub mod routing;
pub use routing::{Route, RoutedAsr};

#[cfg(feature = "indic-onnx")]
pub mod indic;
#[cfg(feature = "indic-onnx")]
pub use indic::{Decoding, IndicConformerAsr};

#[cfg(feature = "tinyasr")]
pub mod tiny;
#[cfg(feature = "tinyasr")]
pub use tiny::TinyAsr;

#[cfg(feature = "whisper")]
mod whisper;
#[cfg(feature = "whisper")]
pub use whisper::WhisperAsr;
