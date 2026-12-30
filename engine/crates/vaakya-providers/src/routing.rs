//! Per-language routing profile: (language, task) → ordered provider chain.
//!
//! User requirement (2026-12-24): "keep APIs specific to a language or
//! conversion, people can switch immediately". The profile is plain JSON
//! (stored per user by the Payload app and sent with each job), so switching
//! a provider in the UI changes the very next job; nothing is cached here.
//!
//! Matching order for a language code `xx`: user rule for `xx` → user rule for
//! its group (`indic` / `world`) → user `*` → built-in defaults in the same
//! order. Within one chain, targets are tried left to right (fallbacks).

use crate::ProviderSpec;
use serde::{Deserialize, Serialize};
use vaakya_core::translit::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Transcribe,
    TransliterateRoman,
    Translate,
    Polish,
    Tts,
}

/// Engines that ship with Vaakya (no key, uses pool minutes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuiltinEngine {
    /// AI4Bharat IndicConformer (22 Indic languages, native script).
    IndicConformer,
    /// whisper.cpp large-v3-turbo (world languages; speech → English translate).
    Whisper,
    /// Hinglish Whisper fine-tune that writes Roman script directly (Hindi).
    Apex,
    /// Vaakya's rule + lexicon transliterator (vaakya-core translit).
    VaakyaTranslit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Target {
    Builtin {
        engine: BuiltinEngine,
    },
    /// A user provider, matched against `ProviderSpec::name` then `kind`.
    Byok {
        provider: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
}

impl Target {
    pub fn builtin(engine: BuiltinEngine) -> Self {
        Target::Builtin { engine }
    }
    pub fn byok(provider: &str) -> Self {
        Target::Byok {
            provider: provider.into(),
            model: None,
        }
    }
    pub fn is_byok(&self) -> bool {
        matches!(self, Target::Byok { .. })
    }
    pub fn label(&self) -> String {
        match self {
            Target::Builtin { engine } => format!("builtin:{}", builtin_id(*engine)),
            Target::Byok { provider, .. } => provider.clone(),
        }
    }
}

pub fn builtin_id(e: BuiltinEngine) -> &'static str {
    match e {
        BuiltinEngine::IndicConformer => "indic_conformer",
        BuiltinEngine::Whisper => "whisper",
        BuiltinEngine::Apex => "apex",
        BuiltinEngine::VaakyaTranslit => "vaakya_translit",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// ISO 639-1 code, `indic`, `world`, or `*`.
    pub language: String,
    pub task: Task,
    /// Tried in order; empty = "not offered" for this language/task.
    pub chain: Vec<Target>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingProfile {
    #[serde(default = "v1")]
    pub version: u32,
    /// The user's overrides only; defaults are applied underneath.
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn v1() -> u32 {
    1
}

impl Default for RoutingProfile {
    fn default() -> Self {
        Self {
            version: 1,
            rules: vec![],
        }
    }
}

/// Is this an Indic language the built-in Indic engine covers?
pub fn is_indic(code: &str) -> bool {
    Lang::from_code(code).is_some()
}

/// Built-in defaults (measured choices: reports/ASR_INDIC_SUMMARY.md).
pub fn default_rules() -> Vec<Rule> {
    use BuiltinEngine::*;
    let r = |language: &str, task, chain: Vec<BuiltinEngine>| Rule {
        language: language.into(),
        task,
        chain: chain.into_iter().map(Target::builtin).collect(),
    };
    vec![
        r("indic", Task::Transcribe, vec![IndicConformer, Whisper]),
        r("*", Task::Transcribe, vec![Whisper]),
        // Hindi Roman (Hinglish) = IndicConformer native + transliterator, like
        // every Indic language (measured, reports/ASR_INDIC_SUMMARY.md §2: FLEURS
        // hi Roman-loose WER 0.082 vs 0.310 for Apex, ~40x faster). Apex is
        // opt-in: a user rule `hi × transliterate_roman → [apex, vaakya_translit]`.
        r("indic", Task::TransliterateRoman, vec![VaakyaTranslit]),
        r("*", Task::TransliterateRoman, vec![]),
        // Built-in translation is Whisper's speech → English only.
        r("*", Task::Translate, vec![Whisper]),
        r("*", Task::Polish, vec![]),
        r("*", Task::Tts, vec![]),
    ]
}

fn keys(lang: Option<&str>) -> Vec<String> {
    match lang.map(crate::words::base_lang).filter(|l| !l.is_empty()) {
        Some(l) => {
            let group = if is_indic(&l) { "indic" } else { "world" };
            vec![l, group.into(), "*".into()]
        }
        None => vec!["auto".into(), "*".into()],
    }
}

fn find<'a>(rules: &'a [Rule], key: &str, task: Task) -> Option<&'a Rule> {
    rules
        .iter()
        .rev() // later rules win (an upsert appends)
        .find(|r| r.task == task && r.language.eq_ignore_ascii_case(key))
}

/// A chain ready to run: targets whose provider credentials are present.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub chain: Vec<Target>,
    /// Which rule matched, e.g. "user:ta" or "default:indic".
    pub matched: String,
    /// Targets dropped because the user has no working key for them.
    pub skipped: Vec<String>,
}

impl RoutingProfile {
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    /// Replaces (or adds) the user's rule for `language` × `task`.
    pub fn set(&mut self, language: &str, task: Task, chain: Vec<Target>) {
        self.rules
            .retain(|r| !(r.task == task && r.language.eq_ignore_ascii_case(language)));
        self.rules.push(Rule {
            language: language.to_ascii_lowercase(),
            task,
            chain,
        });
    }

    /// Removes the user's rule so the default applies again.
    pub fn reset(&mut self, language: &str, task: Task) {
        self.rules
            .retain(|r| !(r.task == task && r.language.eq_ignore_ascii_case(language)));
    }

    /// The chain configured for `language` × `task` (ignores credentials).
    pub fn chain_for(&self, language: Option<&str>, task: Task) -> (Vec<Target>, String) {
        let defaults = default_rules();
        for (src, rules) in [("user", &self.rules), ("default", &defaults)] {
            for k in keys(language) {
                if let Some(r) = find(rules, &k, task) {
                    return (r.chain.clone(), format!("{src}:{k}"));
                }
            }
        }
        (vec![], "none".into())
    }

    /// The chain to run, keeping only BYOK targets the user has a key for.
    /// If every user target is unavailable, the default chain is used.
    pub fn resolve(
        &self,
        language: Option<&str>,
        task: Task,
        providers: &[ProviderSpec],
    ) -> Resolved {
        let (chain, matched) = self.chain_for(language, task);
        let mut skipped = vec![];
        let kept: Vec<Target> = chain
            .into_iter()
            .filter(|t| match t {
                Target::Builtin { .. } => true,
                Target::Byok { provider, .. } => {
                    let ok = find_provider(providers, provider).is_some();
                    if !ok {
                        skipped.push(provider.clone());
                    }
                    ok
                }
            })
            .collect();
        if kept.is_empty() && !skipped.is_empty() {
            let d = RoutingProfile::default();
            let (chain, m) = d.chain_for(language, task);
            return Resolved {
                chain,
                matched: m,
                skipped,
            };
        }
        Resolved {
            chain: kept,
            matched,
            skipped,
        }
    }

    /// Human-readable problems (unknown provider ids, empty BYOK-only chains).
    pub fn validate(&self, providers: &[ProviderSpec]) -> Vec<String> {
        let mut out = vec![];
        for r in &self.rules {
            for t in &r.chain {
                if let Target::Byok { provider, .. } = t {
                    if find_provider(providers, provider).is_none() {
                        out.push(format!(
                            "{} / {:?}: no saved key for '{provider}'",
                            r.language, r.task
                        ));
                    }
                }
            }
        }
        out
    }
}

/// Matches a target name against the user's providers (name, then kind).
pub fn find_provider<'a>(providers: &'a [ProviderSpec], id: &str) -> Option<&'a ProviderSpec> {
    providers
        .iter()
        .find(|p| p.name.as_deref() == Some(id))
        .or_else(|| providers.iter().find(|p| p.kind == id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: &str) -> ProviderSpec {
        ProviderSpec::new(kind, "http://127.0.0.1:1", "k")
    }

    #[test]
    fn defaults() {
        let p = RoutingProfile::default();
        let b = |e| Target::builtin(e);
        assert_eq!(
            p.chain_for(Some("ta"), Task::Transcribe).0,
            vec![b(BuiltinEngine::IndicConformer), b(BuiltinEngine::Whisper)]
        );
        assert_eq!(
            p.chain_for(Some("es"), Task::Transcribe).0,
            vec![b(BuiltinEngine::Whisper)]
        );
        assert_eq!(
            p.chain_for(None, Task::Transcribe).0,
            vec![b(BuiltinEngine::Whisper)]
        );
        assert_eq!(
            p.chain_for(Some("hi-IN"), Task::TransliterateRoman).0,
            vec![b(BuiltinEngine::VaakyaTranslit)]
        );
        assert_eq!(
            p.chain_for(Some("te"), Task::TransliterateRoman).0,
            vec![b(BuiltinEngine::VaakyaTranslit)]
        );
        assert!(p.chain_for(Some("en"), Task::Polish).0.is_empty());
    }

    #[test]
    fn user_rules_and_switching() {
        let mut p = RoutingProfile::default();
        p.set(
            "ta",
            Task::Transcribe,
            vec![
                Target::byok("sarvam"),
                Target::builtin(BuiltinEngine::IndicConformer),
            ],
        );
        p.set("world", Task::Transcribe, vec![Target::byok("groq")]);
        let provs = [spec("sarvam"), spec("groq")];
        let r = p.resolve(Some("ta"), Task::Transcribe, &provs);
        assert_eq!(r.matched, "user:ta");
        assert_eq!(r.chain[0], Target::byok("sarvam"));
        // Telugu has no user rule → default Indic chain.
        assert_eq!(
            p.resolve(Some("te"), Task::Transcribe, &provs).matched,
            "default:indic"
        );
        assert_eq!(
            p.resolve(Some("fr"), Task::Transcribe, &provs).matched,
            "user:world"
        );
        // Switch instantly: replace the Tamil rule.
        p.set("ta", Task::Transcribe, vec![Target::byok("groq")]);
        assert_eq!(p.rules.iter().filter(|r| r.language == "ta").count(), 1);
        assert_eq!(
            p.resolve(Some("ta"), Task::Transcribe, &provs).chain,
            vec![Target::byok("groq")]
        );
        p.reset("ta", Task::Transcribe);
        assert_eq!(
            p.resolve(Some("ta"), Task::Transcribe, &provs).matched,
            "default:indic"
        );
    }

    #[test]
    fn missing_keys_fall_back_to_defaults() {
        let mut p = RoutingProfile::default();
        p.set("ta", Task::Transcribe, vec![Target::byok("deepgram")]);
        let r = p.resolve(Some("ta"), Task::Transcribe, &[]);
        assert_eq!(r.skipped, vec!["deepgram"]);
        assert_eq!(r.matched, "default:indic");
        assert_eq!(p.validate(&[]).len(), 1);
    }

    #[test]
    fn json_roundtrip_is_ui_friendly() {
        let j = r#"{"rules":[{"language":"hi","task":"transliterate_roman",
            "chain":[{"type":"byok","provider":"sarvam"},{"type":"builtin","engine":"vaakya_translit"}]}]}"#;
        let p = RoutingProfile::from_json(j).unwrap();
        assert_eq!(p.version, 1);
        let back: RoutingProfile =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back, p);
        assert_eq!(
            p.resolve(Some("hi"), Task::TransliterateRoman, &[spec("sarvam")])
                .chain[0],
            Target::byok("sarvam")
        );
    }

    #[test]
    fn named_providers() {
        let mut a = spec("openai-compatible");
        a.name = Some("my-ollama".into());
        let provs = [spec("openai"), a];
        assert_eq!(
            find_provider(&provs, "my-ollama").unwrap().kind,
            "openai-compatible"
        );
        assert_eq!(find_provider(&provs, "openai").unwrap().kind, "openai");
        assert!(find_provider(&provs, "groq").is_none());
    }
}
