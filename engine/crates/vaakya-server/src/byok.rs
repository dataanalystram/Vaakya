//! Provider routing for jobs: turns a job's routing profile and the user's
//! keys into the ASR chain and the optional BYOK transliterator, plus the
//! `/v1/routing/resolve` and `/v1/text` endpoints.

use crate::jobs::JobRequest;
use crate::pipeline::OutputScript;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use vaakya_asr::Asr;
use vaakya_core::translit::{self, Lang, RomanOptions};
use vaakya_providers::routing::{default_rules, find_provider};
use vaakya_providers::{
    build_llm, BuiltinEngine, FallbackAsr, Llm, ProviderSpec, RoutingProfile, Target, Task,
    TextRequest, TextTask,
};

/// Kinds that run without a key (local servers).
fn keyless(kind: &str) -> bool {
    matches!(
        kind,
        "ollama"
            | "ollama_local"
            | "lmstudio"
            | "whispercpp"
            | "whisper_cpp_local"
            | "whisper-cpp"
            | "openai-compatible"
            | "openai_compatible"
    )
}

/// Keys of the request that can actually be used. A hosted provider without
/// a key happens after an engine restart (keys are never persisted).
pub fn usable_providers(req: &JobRequest, notes: &mut Vec<String>) -> Vec<ProviderSpec> {
    req.all_providers()
        .into_iter()
        .filter(|p| {
            let ok = !p.api_key.is_empty() || keyless(&p.kind);
            if !ok {
                notes.push(format!(
                    "{}: key not available (engine restarted since the job was sent); resubmit to use it",
                    p.label()
                ));
            }
            ok
        })
        .collect()
}

pub struct JobPlan {
    pub asr: FallbackAsr,
    pub roman_direct: bool,
    pub llm_roman: Option<(Box<dyn Llm>, String)>,
    pub notes: Vec<String>,
}

/// Keeps the first general built-in step (Indic vs world is decided inside
/// the engine's own ASR) so a failing built-in is not run twice.
fn dedupe_builtin(chain: Vec<Target>) -> Vec<Target> {
    let mut seen = false;
    chain
        .into_iter()
        .filter(|t| match t {
            Target::Builtin {
                engine: BuiltinEngine::Apex | BuiltinEngine::VaakyaTranslit,
            } => true,
            Target::Builtin { .. } => !std::mem::replace(&mut seen, true),
            Target::Byok { .. } => true,
        })
        .collect()
}

pub fn plan(req: &JobRequest, builtin: Arc<dyn Asr>) -> JobPlan {
    let mut notes = vec![];
    let specs = usable_providers(req, &mut notes);
    let lang = req.language.as_deref();
    let mut roman_direct = false;
    let mut llm_roman = None;
    let chain = match (&req.routing, &req.provider) {
        // Legacy single own key: that provider only (never our pool).
        (None, Some(p)) => vec![Target::byok(p.label())],
        (profile, _) => {
            let profile = profile.clone().unwrap_or_default();
            let resolved = profile.resolve(lang, Task::Transcribe, &specs);
            let mut chain = resolved.chain;
            // The job names an own key (project "use my key" or the routed
            // provider): it must run, and built-in fallbacks stay only when
            // the user's own rule lists them (pool minutes are their choice).
            if let Some(p) = &req.provider {
                if !resolved.matched.starts_with("user:") {
                    chain.retain(Target::is_byok);
                }
                let own = Target::byok(p.label());
                if !chain.iter().any(|t| {
                    matches!(t, Target::Byok { provider, .. } if provider == p.label() || provider == &p.kind)
                }) {
                    chain.insert(0, own);
                }
            }
            if req.script != OutputScript::Native {
                let rc = profile.resolve(lang, Task::TransliterateRoman, &specs);
                let apex = Target::builtin(BuiltinEngine::Apex);
                if req.script == OutputScript::Roman
                    && req.provider.is_none()
                    && rc.chain.first() == Some(&apex)
                {
                    roman_direct = true;
                    chain.insert(0, apex.clone());
                }
                if let Some(Target::Byok { provider, model }) =
                    rc.chain.iter().find(|t| **t != apex)
                {
                    if let Some(s) = find_provider(&specs, provider) {
                        let mut s = s.clone();
                        if model.is_some() {
                            s.model = model.clone();
                        }
                        match build_llm(&s) {
                            Ok(l) => llm_roman = Some((l, provider.clone())),
                            Err(e) => notes.push(e.to_string()),
                        }
                    }
                }
            }
            dedupe_builtin(chain)
        }
    };
    let (asr, problems) = FallbackAsr::from_chain(&chain, &specs, builtin, roman_direct);
    notes.extend(problems);
    JobPlan {
        asr,
        roman_direct,
        llm_roman,
        notes,
    }
}

/// Wraps an [`Llm`] as the pipeline's romanizer.
pub fn romanizer(llm: &dyn Llm) -> impl Fn(&[String], Lang) -> Result<Vec<String>, String> + '_ {
    move |lines: &[String], l: Lang| {
        llm.run(&TextRequest {
            task: TextTask::TransliterateRoman,
            lines,
            source_lang: l.code(),
            target_lang: None,
        })
        .map_err(|e| e.to_string())
    }
}

fn bad(code: StatusCode, error_code: &str, msg: impl Into<String>) -> Response {
    (
        code,
        Json(json!({ "error": msg.into(), "error_code": error_code })),
    )
        .into_response()
}

#[derive(Deserialize)]
pub struct ResolveReq {
    #[serde(default)]
    routing: Option<RoutingProfile>,
    #[serde(default)]
    providers: Vec<ProviderSpec>,
    #[serde(default)]
    language: Option<String>,
    task: Task,
}

/// `POST /v1/routing/resolve`: what would run for this language and task.
/// Lets the UI show the effective chain the moment the user switches.
pub async fn resolve(Json(r): Json<ResolveReq>) -> Response {
    let p = r.routing.unwrap_or_default();
    let res = p.resolve(r.language.as_deref(), r.task, &r.providers);
    Json(json!({
        "chain": res.chain,
        "matched": res.matched,
        "skipped": res.skipped,
        "problems": p.validate(&r.providers),
        "defaults": default_rules(),
    }))
    .into_response()
}

#[derive(Deserialize)]
pub struct TextReq {
    task: TextTask,
    lines: Vec<String>,
    source_lang: String,
    #[serde(default)]
    target_lang: Option<String>,
    #[serde(default)]
    routing: Option<RoutingProfile>,
    #[serde(default)]
    provider: Option<ProviderSpec>,
    #[serde(default)]
    providers: Vec<ProviderSpec>,
    #[serde(default)]
    roman: RomanOptions,
}

/// `POST /v1/text`: caption polish / translate / transliterate through the
/// routed chain. Built-in fallback exists only for transliteration.
pub async fn text(Json(r): Json<TextReq>) -> Response {
    if r.lines.len() > 2000 {
        return bad(StatusCode::BAD_REQUEST, "too_many_lines", "max 2000 lines");
    }
    let out = tokio::task::spawn_blocking(move || run_text(r)).await;
    match out {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err((code, msg))) => bad(StatusCode::UNPROCESSABLE_ENTITY, code, msg),
        Err(e) => bad(StatusCode::INTERNAL_SERVER_ERROR, "internal", e.to_string()),
    }
}

fn run_text(r: TextReq) -> Result<serde_json::Value, (&'static str, String)> {
    let specs: Vec<ProviderSpec> = r
        .provider
        .iter()
        .chain(r.providers.iter())
        .cloned()
        .collect();
    let task = match r.task {
        TextTask::Polish => Task::Polish,
        TextTask::Translate => Task::Translate,
        TextTask::TransliterateRoman => Task::TransliterateRoman,
    };
    let chain = match (&r.routing, &r.provider) {
        (None, Some(p)) => vec![Target::byok(p.label())],
        (p, _) => {
            p.clone()
                .unwrap_or_default()
                .resolve(Some(&r.source_lang), task, &specs)
                .chain
        }
    };
    let mut errors = vec![];
    for t in &chain {
        match t {
            Target::Byok { provider, model } => {
                let Some(s) = find_provider(&specs, provider) else {
                    continue;
                };
                let mut s = s.clone();
                if model.is_some() {
                    s.model = model.clone();
                }
                let res = build_llm(&s).and_then(|l| {
                    l.run(&TextRequest {
                        task: r.task,
                        lines: &r.lines,
                        source_lang: &r.source_lang,
                        target_lang: r.target_lang.as_deref(),
                    })
                });
                match res {
                    Ok(lines) => {
                        return Ok(
                            json!({ "lines": lines, "by": provider, "byok": true, "errors": errors }),
                        )
                    }
                    Err(e) => errors.push(format!("{provider}: {e}")),
                }
            }
            Target::Builtin {
                engine: BuiltinEngine::VaakyaTranslit,
            } if r.task == TextTask::TransliterateRoman => {
                let Some(l) = Lang::from_code(&r.source_lang) else {
                    errors.push(format!(
                        "builtin:vaakya_translit: '{}' is not an Indic language",
                        r.source_lang
                    ));
                    continue;
                };
                let lines: Vec<String> = r
                    .lines
                    .iter()
                    .map(|x| translit::romanize(x, l, &r.roman))
                    .collect();
                return Ok(
                    json!({ "lines": lines, "by": t.label(), "byok": false, "errors": errors }),
                );
            }
            _ => {}
        }
    }
    if errors.is_empty() {
        Err((
            "no_provider",
            "no provider configured for this language and task; add a key under “Use your own AI”"
                .into(),
        ))
    } else {
        Err(("provider_failed", errors.join("; ")))
    }
}

/// A transcript the user's device already fetched (no ASR runs on the server, no key here).
pub struct DeviceAsr {
    label: String,
    tr: vaakya_core::Transcript,
    pub needs_alignment: bool,
}

impl DeviceAsr {
    pub fn from_request(
        d: &crate::jobs::DeviceTranscript,
        language: Option<&str>,
    ) -> Result<Self, String> {
        match d.provider.as_str() {
            "elevenlabs" => {
                if !d.raw.is_object() {
                    return Err("device transcript is not a JSON object".into());
                }
                let dur = d
                    .raw
                    .get("words")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|a| a.last())
                    .and_then(|w| w.get("end"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0);
                let p = vaakya_providers::elevenlabs::parse(&d.raw, dur, language.unwrap_or(""));
                if p.transcript.words.is_empty() {
                    return Err("device transcript has no words".into());
                }
                Ok(Self {
                    label: "device:elevenlabs".into(),
                    tr: p.transcript,
                    needs_alignment: p.needs_alignment,
                })
            }
            other => Err(format!(
                "device transcripts from '{other}' are not supported"
            )),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

impl Asr for DeviceAsr {
    fn name(&self) -> &str {
        &self.label
    }
    fn transcribe(
        &self,
        _pcm: &[f32],
        _opts: &vaakya_asr::AsrOptions,
    ) -> Result<vaakya_core::Transcript, vaakya_asr::AsrError> {
        Ok(self.tr.clone())
    }
}
