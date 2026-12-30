//! Runs a resolved routing chain as one [`Asr`]: tries each target in order
//! and records which one served, whether it was a user key (BYOK, billed by
//! the provider) and whether its word times need alignment.

use crate::routing::{find_provider, BuiltinEngine, Target};
use crate::{build_asr, ByokAsr, ProviderSpec};
use std::sync::{Arc, Mutex};
use vaakya_asr::{Asr, AsrError, AsrOptions};
use vaakya_core::Transcript;

pub enum Step {
    /// The engine's own ASR. `roman` asks it for direct Roman output (Apex).
    Builtin {
        label: String,
        asr: Arc<dyn Asr>,
        roman: bool,
    },
    Byok(ByokAsr),
}

impl Step {
    pub fn label(&self) -> &str {
        match self {
            Step::Builtin { label, .. } => label,
            Step::Byok(b) => b.name(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Served {
    /// Target label that produced the transcript ("builtin:whisper", "groq").
    pub by: String,
    pub byok: bool,
    pub needs_alignment: bool,
    /// Output is already Roman script (Apex / provider roman mode).
    pub roman: bool,
    /// Errors of the targets tried before it.
    pub errors: Vec<String>,
}

pub struct FallbackAsr {
    steps: Vec<Step>,
    served: Mutex<Served>,
    name: String,
}

impl FallbackAsr {
    pub fn new(steps: Vec<Step>) -> Self {
        let name = steps.iter().map(Step::label).collect::<Vec<_>>().join(">");
        Self {
            steps,
            served: Mutex::new(Served::default()),
            name,
        }
    }

    /// Builds the steps for a resolved chain. `builtin` is the engine's own
    /// ASR (it routes Indic vs world internally); `roman` is true when the
    /// job wants Roman output and the chain may use a direct-Roman engine.
    pub fn from_chain(
        chain: &[Target],
        providers: &[ProviderSpec],
        builtin: Arc<dyn Asr>,
        roman: bool,
    ) -> (Self, Vec<String>) {
        let mut steps = vec![];
        let mut problems = vec![];
        for t in chain {
            match t {
                Target::Builtin { engine } => {
                    if *engine == BuiltinEngine::VaakyaTranslit {
                        continue; // text-only engine, not an ASR
                    }
                    let is_apex = *engine == BuiltinEngine::Apex;
                    if is_apex && !roman {
                        continue;
                    }
                    steps.push(Step::Builtin {
                        label: t.label(),
                        asr: builtin.clone(),
                        roman: is_apex,
                    });
                }
                Target::Byok { provider, model } => match find_provider(providers, provider) {
                    Some(spec) => {
                        let mut s = spec.clone();
                        if model.is_some() {
                            s.model = model.clone();
                        }
                        match build_asr(&s) {
                            Ok(a) => steps.push(Step::Byok(a)),
                            Err(e) => problems.push(e.to_string()),
                        }
                    }
                    None => problems.push(format!("no saved key for '{provider}'")),
                },
            }
        }
        (Self::new(steps), problems)
    }

    pub fn served(&self) -> Served {
        self.served.lock().unwrap().clone()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// True when every step is a user key (the job must not use pool minutes).
    pub fn all_byok(&self) -> bool {
        !self.steps.is_empty() && self.steps.iter().all(|s| matches!(s, Step::Byok(_)))
    }
}

impl Asr for FallbackAsr {
    fn name(&self) -> &str {
        &self.name
    }

    fn transcribe(&self, pcm: &[f32], opts: &AsrOptions) -> Result<Transcript, AsrError> {
        let mut errors = vec![];
        for s in &self.steps {
            let r = match s {
                Step::Builtin { asr, roman, label } => {
                    let mut o = opts.clone();
                    o.roman = *roman;
                    asr.transcribe(pcm, &o).map(|t| {
                        let is_roman = *roman
                            && vaakya_core::translit::detect_script(&t.text())
                                == vaakya_core::translit::Script::Latn;
                        (t, label.clone(), false, false, is_roman)
                    })
                }
                Step::Byok(b) => b
                    .transcribe_detailed(pcm, opts)
                    .map(|t| {
                        (
                            t.transcript,
                            b.name().to_string(),
                            true,
                            t.needs_alignment,
                            t.roman,
                        )
                    })
                    .map_err(AsrError::from),
            };
            match r {
                Ok((t, by, byok, needs_alignment, roman)) => {
                    *self.served.lock().unwrap() = Served {
                        by,
                        byok,
                        needs_alignment,
                        roman,
                        errors,
                    };
                    return Ok(t);
                }
                Err(e) => errors.push(format!("{}: {e}", s.label())),
            }
        }
        let msg = if errors.is_empty() {
            "no transcription provider configured for this language".to_string()
        } else {
            errors.join("; ")
        };
        *self.served.lock().unwrap() = Served {
            errors,
            ..Default::default()
        };
        Err(AsrError::Inference(msg))
    }

    fn detect_language(&self, pcm: &[f32], threads: i32) -> Option<String> {
        self.steps.iter().find_map(|s| match s {
            Step::Builtin { asr, .. } => asr.detect_language(pcm, threads),
            Step::Byok(_) => None,
        })
    }
}
