//! Bring-your-own-key (BYOK) provider adapters and per-language routing.
//!
//! * [`Asr`](vaakya_asr::Asr) for hosted/local speech-to-text: any OpenAI-compatible
//!   server (OpenAI, Groq, OpenRouter, Ollama, LM Studio, vLLM, a whisper.cpp
//!   server), Deepgram, AssemblyAI, ElevenLabs Scribe, Gemini and Sarvam.
//! * [`Llm`] for caption text tasks (polish, translate, transliterate to Roman)
//!   on chat models (OpenAI-compatible, Gemini) and Sarvam's dedicated
//!   transliterate/translate endpoints.
//! * [`Tts`] for voice-over (OpenAI-compatible, ElevenLabs, Sarvam).
//! * [`routing::RoutingProfile`]: (language, task) → provider chain with
//!   fallbacks, stored per user as JSON so the UI can switch instantly.
//!
//! Every adapter is blocking (ureq) because the engine runs jobs on blocking
//! threads. Keys never leave the request they arrive with: [`ProviderSpec`]
//! skips `api_key` when serialised so job records on disk never hold one.
//! Tests talk only to local mock HTTP servers; no real provider was called.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use vaakya_asr::{Asr, AsrError, AsrOptions};
use vaakya_core::Transcript;

pub mod assemblyai;
pub mod audio;
pub mod chain;
pub mod deepgram;
pub mod elevenlabs;
pub mod gemini;
pub mod http;
pub mod openai;
pub mod routing;
pub mod sarvam;
pub mod words;

pub use chain::{FallbackAsr, Served};
pub use routing::{BuiltinEngine, RoutingProfile, Rule, Target, Task};

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("{provider}: key rejected (HTTP {status})")]
    Auth { provider: String, status: u16 },
    #[error("{provider}: rate limited / out of quota (HTTP 429)")]
    RateLimited { provider: String },
    #[error("{provider}: HTTP {status}: {body}")]
    Http {
        provider: String,
        status: u16,
        body: String,
    },
    #[error("{provider}: network: {msg}")]
    Network { provider: String, msg: String },
    #[error("{provider}: unexpected response: {msg}")]
    Parse { provider: String, msg: String },
    #[error("{provider}: {msg}")]
    Unsupported { provider: String, msg: String },
    #[error("{provider}: job failed: {msg}")]
    Job { provider: String, msg: String },
}

impl ProviderError {
    pub(crate) fn parse(provider: &str, msg: impl Into<String>) -> Self {
        Self::Parse {
            provider: provider.to_string(),
            msg: msg.into(),
        }
    }
    pub(crate) fn unsupported(provider: &str, msg: impl Into<String>) -> Self {
        Self::Unsupported {
            provider: provider.to_string(),
            msg: msg.into(),
        }
    }
    /// Stable code for UI messages.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Auth { .. } => "provider_auth",
            Self::RateLimited { .. } => "provider_rate_limited",
            Self::Http { .. } => "provider_http",
            Self::Network { .. } => "provider_unreachable",
            Self::Parse { .. } => "provider_bad_response",
            Self::Unsupported { .. } => "provider_unsupported",
            Self::Job { .. } => "provider_job_failed",
        }
    }
}

impl From<ProviderError> for AsrError {
    fn from(e: ProviderError) -> Self {
        AsrError::Inference(e.to_string())
    }
}

/// Which API dialect a provider speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dialect {
    OpenAi,
    WhisperCppServer,
    Deepgram,
    AssemblyAi,
    ElevenLabs,
    Gemini,
    Sarvam,
    Anthropic,
}

/// One user provider as sent by the Payload app (`provider: {kind, base_url,
/// api_key, model}` in the job request). `kind` is the catalogue id from
/// web/src/lib/byok/providers.ts.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ProviderSpec {
    pub kind: String,
    /// Optional label so one profile can hold two keys of the same kind;
    /// routing targets match `name` first, then `kind`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub base_url: String,
    /// Never serialised (job records and API responses must not carry keys).
    #[serde(skip_serializing)]
    pub api_key: String,
    pub model: Option<String>,
    /// TTS voice id / speaker.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
}

impl std::fmt::Debug for ProviderSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProviderSpec")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("base_url", &self.base_url)
            .field("api_key", &if self.api_key.is_empty() { "" } else { "***" })
            .field("model", &self.model)
            .finish()
    }
}

impl ProviderSpec {
    pub fn new(kind: &str, base_url: &str, api_key: &str) -> Self {
        Self {
            kind: kind.into(),
            base_url: base_url.into(),
            api_key: api_key.into(),
            ..Default::default()
        }
    }

    pub fn label(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.kind)
    }

    pub fn dialect(&self) -> Option<Dialect> {
        Some(match self.kind.as_str() {
            "openai" | "groq" | "openrouter" | "ollama" | "ollama_local" | "lmstudio"
            | "openai-compatible" | "openai_compatible" | "vllm" | "localai" => Dialect::OpenAi,
            "whispercpp" | "whisper_cpp_local" | "whisper-cpp" => Dialect::WhisperCppServer,
            "deepgram" => Dialect::Deepgram,
            "assemblyai" => Dialect::AssemblyAi,
            "elevenlabs" => Dialect::ElevenLabs,
            "gemini" => Dialect::Gemini,
            "sarvam" => Dialect::Sarvam,
            "anthropic" => Dialect::Anthropic,
            _ => return None,
        })
    }

    /// Base URL with the provider default filled in and no trailing slash.
    /// Ollama's catalogue address has no `/v1`; its OpenAI API lives there.
    pub fn base(&self) -> String {
        let b = if self.base_url.trim().is_empty() {
            default_base(&self.kind).to_string()
        } else {
            self.base_url.trim().to_string()
        };
        let b = b.trim_end_matches('/').to_string();
        if matches!(self.kind.as_str(), "ollama" | "ollama_local") && !b.ends_with("/v1") {
            format!("{b}/v1")
        } else {
            b
        }
    }
}

/// Provider defaults (same as web/src/lib/byok/providers.ts).
pub fn default_base(kind: &str) -> &'static str {
    match kind {
        "openai" => "https://api.openai.com/v1",
        "groq" => "https://api.groq.com/openai/v1",
        "openrouter" => "https://openrouter.ai/api/v1",
        "ollama" | "ollama_local" => "http://localhost:11434/v1",
        "lmstudio" => "http://localhost:1234/v1",
        "whispercpp" | "whisper_cpp_local" | "whisper-cpp" => "http://127.0.0.1:8080",
        "deepgram" => "https://api.deepgram.com/v1",
        "assemblyai" => "https://api.assemblyai.com/v2",
        "elevenlabs" => "https://api.elevenlabs.io/v1",
        "gemini" => "https://generativelanguage.googleapis.com/v1beta",
        "sarvam" => "https://api.sarvam.ai",
        "anthropic" => "https://api.anthropic.com/v1",
        _ => "http://localhost:8000/v1",
    }
}

/// Default speech model per provider (overridable by `ProviderSpec::model`).
pub fn default_asr_model(kind: &str) -> &'static str {
    match kind {
        "groq" => "whisper-large-v3-turbo",
        "openai" => "whisper-1",
        "deepgram" => "nova-3",
        "assemblyai" => "universal",
        "elevenlabs" => "scribe_v1",
        "gemini" => "gemini-2.5-flash",
        "sarvam" => "saarika:v2.5",
        _ => "whisper-1",
    }
}

/// Result of a provider transcription with the metadata the pipeline needs.
#[derive(Debug, Clone)]
pub struct ProviderTranscript {
    pub transcript: Transcript,
    /// True when the provider returned no per-word times and the words were
    /// spread over segment times (or the whole clip): the caller should run
    /// the forced aligner before burning captions.
    pub needs_alignment: bool,
    /// True when the text came back in Roman script by request (Hinglish).
    pub roman: bool,
}

/// A speech-to-text adapter. Every one also implements [`Asr`].
pub trait ProviderAsr: Send + Sync {
    fn provider(&self) -> &str;
    fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError>;
}

/// Boxed provider ASR that remembers whether the last call needs alignment.
pub struct ByokAsr {
    inner: Box<dyn ProviderAsr>,
    label: String,
    last_needs_alignment: Mutex<bool>,
}

impl ByokAsr {
    pub fn new(inner: Box<dyn ProviderAsr>) -> Self {
        let label = inner.provider().to_string();
        Self {
            inner,
            label,
            last_needs_alignment: Mutex::new(false),
        }
    }
    pub fn last_needs_alignment(&self) -> bool {
        *self.last_needs_alignment.lock().unwrap()
    }
    pub fn transcribe_detailed(
        &self,
        pcm: &[f32],
        opts: &AsrOptions,
    ) -> Result<ProviderTranscript, ProviderError> {
        let r = self.inner.transcribe_detailed(pcm, opts)?;
        *self.last_needs_alignment.lock().unwrap() = r.needs_alignment;
        Ok(r)
    }
}

impl Asr for ByokAsr {
    fn name(&self) -> &str {
        &self.label
    }
    fn transcribe(&self, pcm: &[f32], opts: &AsrOptions) -> Result<Transcript, AsrError> {
        Ok(self.transcribe_detailed(pcm, opts)?.transcript)
    }
}

/// Caption text tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextTask {
    /// Fix casing/punctuation/obvious ASR slips without changing meaning.
    Polish,
    /// Translate into `target`.
    Translate,
    /// Write the same words in Roman (Latin) script, e.g. Hinglish.
    TransliterateRoman,
}

#[derive(Debug, Clone)]
pub struct TextRequest<'a> {
    pub task: TextTask,
    /// Caption lines; the answer has exactly one line per input line.
    pub lines: &'a [String],
    /// ISO 639-1 of the input.
    pub source_lang: &'a str,
    /// ISO 639-1 target (translate only).
    pub target_lang: Option<&'a str>,
}

/// A chat model (or a dedicated text API) used for caption text tasks.
pub trait Llm: Send + Sync {
    fn provider(&self) -> &str;
    /// One chat turn: system + user → assistant text.
    fn complete(&self, system: &str, user: &str) -> Result<String, ProviderError>;
    /// Runs a caption task line by line. Default: one chat call that must
    /// answer with a JSON array of the same length.
    fn run(&self, req: &TextRequest) -> Result<Vec<String>, ProviderError> {
        if req.lines.is_empty() {
            return Ok(vec![]);
        }
        let (system, user) = words::text_task_prompt(req);
        let out = self.complete(&system, &user)?;
        words::parse_line_array(self.provider(), &out, req.lines.len())
    }
}

/// Synthesised speech.
#[derive(Debug, Clone)]
pub struct TtsAudio {
    pub bytes: Vec<u8>,
    pub mime: String,
}

pub trait Tts: Send + Sync {
    fn provider(&self) -> &str;
    fn synthesize(
        &self,
        text: &str,
        lang: &str,
        voice: Option<&str>,
    ) -> Result<TtsAudio, ProviderError>;
}

/// Speech-to-text adapter for a provider spec.
pub fn build_asr(spec: &ProviderSpec) -> Result<ByokAsr, ProviderError> {
    let d = spec.dialect().ok_or_else(|| {
        ProviderError::unsupported(&spec.kind, "unknown provider kind for transcription")
    })?;
    let inner: Box<dyn ProviderAsr> = match d {
        Dialect::OpenAi => Box::new(openai::OpenAiAsr::new(spec.clone(), false)),
        Dialect::WhisperCppServer => Box::new(openai::OpenAiAsr::new(spec.clone(), true)),
        Dialect::Deepgram => Box::new(deepgram::DeepgramAsr::new(spec.clone())),
        Dialect::AssemblyAi => Box::new(assemblyai::AssemblyAiAsr::new(spec.clone())),
        Dialect::ElevenLabs => Box::new(elevenlabs::ElevenLabsAsr::new(spec.clone())),
        Dialect::Gemini => Box::new(gemini::GeminiAsr::new(spec.clone())),
        Dialect::Sarvam => Box::new(sarvam::SarvamAsr::new(spec.clone())),
        Dialect::Anthropic => {
            return Err(ProviderError::unsupported(
                &spec.kind,
                "this provider has no speech-to-text API",
            ))
        }
    };
    Ok(ByokAsr::new(inner))
}

/// Text-task adapter for a provider spec.
pub fn build_llm(spec: &ProviderSpec) -> Result<Box<dyn Llm>, ProviderError> {
    let d = spec
        .dialect()
        .ok_or_else(|| ProviderError::unsupported(&spec.kind, "unknown provider kind"))?;
    Ok(match d {
        Dialect::OpenAi => Box::new(openai::OpenAiChat::new(spec.clone())),
        Dialect::Gemini => Box::new(gemini::GeminiChat::new(spec.clone())),
        Dialect::Sarvam => Box::new(sarvam::SarvamText::new(spec.clone())),
        _ => {
            return Err(ProviderError::unsupported(
                &spec.kind,
                "no text model adapter for this provider",
            ))
        }
    })
}

/// Voice adapter for a provider spec.
pub fn build_tts(spec: &ProviderSpec) -> Result<Box<dyn Tts>, ProviderError> {
    let d = spec
        .dialect()
        .ok_or_else(|| ProviderError::unsupported(&spec.kind, "unknown provider kind"))?;
    Ok(match d {
        Dialect::OpenAi => Box::new(openai::OpenAiTts::new(spec.clone())),
        Dialect::ElevenLabs => Box::new(elevenlabs::ElevenLabsTts::new(spec.clone())),
        Dialect::Sarvam => Box::new(sarvam::SarvamTts::new(spec.clone())),
        _ => {
            return Err(ProviderError::unsupported(
                &spec.kind,
                "no voice adapter for this provider",
            ))
        }
    })
}
