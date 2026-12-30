//! The processing pipeline for one job (runs on a blocking thread).

use serde::{Deserialize, Serialize};
use std::path::Path;
use vaakya_asr::{Asr, AsrOptions};
use vaakya_core::export::{self, AssOptions};
use vaakya_core::metering::{billed_seconds, Meter, Quota, UsageRecord};
use vaakya_core::segment::{self, Cue, SegmentParams};
use vaakya_core::translit::{self, Lang, RomanOptions, Script};
use vaakya_core::trim::{self, TrimParams, TrimPlan};
use vaakya_core::{audio, vad, Transcript, Word};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OutputScript {
    #[default]
    Native,
    Roman,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timings {
    pub decode_ms: u64,
    pub asr_ms: u64,
    pub post_ms: u64,
    /// Audio seconds processed per wall-clock second of ASR.
    pub asr_speed_x: f64,
    pub script_retry: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    pub transcript: Transcript,
    pub roman_words: Option<Vec<Word>>,
    pub cues: Vec<Cue>,
    pub cues_roman: Option<Vec<Cue>>,
    pub srt: String,
    pub srt_roman: Option<String>,
    pub vtt: String,
    pub ass: String,
    pub trim: Option<TrimPlan>,
    pub usage: Vec<UsageRecord>,
    pub timings: Timings,
    pub warnings: Vec<String>,
    /// Which provider/engine produced the transcript ("builtin:whisper", "groq").
    #[serde(default)]
    pub asr_provider: Option<String>,
    /// Transcript came from the user's own key (provider bills them; no pool minutes).
    #[serde(default)]
    pub byok: bool,
    /// Provider returned no per-word times; word times are estimates and the
    /// aligner should run before burning captions.
    #[serde(default)]
    pub needs_alignment: bool,
    /// Who produced the Roman text ("builtin:vaakya_translit", "sarvam", "builtin:apex").
    #[serde(default)]
    pub roman_provider: Option<String>,
}

/// Transliterates caption lines (space-separated words) into Roman script.
pub type Romanizer<'a> = dyn Fn(&[String], Lang) -> Result<Vec<String>, String> + 'a;

/// Optional hooks from provider routing.
#[derive(Default)]
pub struct Ext<'a> {
    /// The ASR may answer in Roman script on purpose (Hinglish engine):
    /// Latin output is accepted and not re-prompted by the script guard.
    pub roman_direct: bool,
    /// BYOK transliterator (e.g. Sarvam / an LLM) tried before the built-in one.
    pub romanizer: Option<(&'a Romanizer<'a>, String)>,
}

/// Words per line sent to a BYOK transliterator.
const ROMAN_LINE_WORDS: usize = 30;

/// Romanizes words through `f` line by line; a line whose answer does not
/// have one token per input word falls back to the built-in transliterator.
fn romanize_ext(
    words: &[Word],
    l: Lang,
    roman: &RomanOptions,
    f: &Romanizer,
    label: &str,
    warnings: &mut Vec<String>,
) -> (Vec<Word>, bool) {
    let chunks: Vec<&[Word]> = words.chunks(ROMAN_LINE_WORDS).collect();
    let lines: Vec<String> = chunks
        .iter()
        .map(|c| {
            c.iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    let answer = match f(&lines, l) {
        Ok(a) if a.len() == lines.len() => a,
        Ok(_) => {
            warnings.push(format!(
                "{label}: wrong number of lines; used built-in transliteration"
            ));
            return (
                segment::map_text(words, |t| translit::romanize(t, l, roman)),
                false,
            );
        }
        Err(e) => {
            warnings.push(format!("{label}: {e}; used built-in transliteration"));
            return (
                segment::map_text(words, |t| translit::romanize(t, l, roman)),
                false,
            );
        }
    };
    let mut out = Vec::with_capacity(words.len());
    let mut mismatched = 0;
    for (c, a) in chunks.iter().zip(&answer) {
        let toks: Vec<&str> = a.split_whitespace().collect();
        if toks.len() == c.len() {
            out.extend(c.iter().zip(toks).map(|(w, t)| Word {
                text: t.to_string(),
                ..w.clone()
            }));
        } else {
            mismatched += 1;
            out.extend(segment::map_text(c, |t| translit::romanize(t, l, roman)));
        }
    }
    if mismatched > 0 {
        warnings.push(format!(
            "{label}: {mismatched} of {} lines did not keep word boundaries; built-in transliteration used for those",
            chunks.len()
        ));
    }
    (out, mismatched < chunks.len())
}

#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("decode: {0}")]
    Decode(String),
    #[error("{0}")]
    Quota(String),
    #[error("asr: {0}")]
    Asr(String),
}

impl PipelineError {
    pub fn code(&self) -> &'static str {
        match self {
            PipelineError::Decode(_) => "decode_failed",
            PipelineError::Quota(_) => "insufficient_quota",
            PipelineError::Asr(_) => "asr_failed",
        }
    }
}

/// Native-script nudge used when the model answers in the wrong script.
fn script_prompt(l: Lang) -> &'static str {
    match l {
        Lang::Hi | Lang::Ne | Lang::Sa => "नमस्ते, आज हम बात करेंगे।",
        Lang::Mr => "नमस्कार, आज आपण बोलूया.",
        Lang::Bn | Lang::As => "নমস্কার, আজ আমরা কথা বলব।",
        Lang::Pa => "ਸਤ ਸ੍ਰੀ ਅਕਾਲ, ਅੱਜ ਅਸੀਂ ਗੱਲ ਕਰਾਂਗੇ।",
        Lang::Gu => "નમસ્તે, આજે આપણે વાત કરીશું.",
        Lang::Or => "ନମସ୍କାର, ଆଜି ଆମେ କଥା ହେବା।",
        Lang::Ta => "வணக்கம், இன்று நாம் பேசலாம்.",
        Lang::Te => "నమస్కారం, ఈ రోజు మనం మాట్లాడుకుందాం.",
        Lang::Kn => "ನಮಸ್ಕಾರ, ಇಂದು ನಾವು ಮಾತನಾಡೋಣ.",
        Lang::Ml => "നമസ്കാരം, ഇന്ന് നമുക്ക് സംസാരിക്കാം.",
        Lang::Ur | Lang::Sd => "السلام علیکم، آج ہم بات کریں گے۔",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run(
    asr: &dyn Asr,
    media: &Path,
    job_id: &str,
    account: &str,
    language: Option<&str>,
    script: OutputScript,
    roman: &RomanOptions,
    seg: &SegmentParams,
    trim_params: Option<&TrimParams>,
    quota: &Quota,
    threads: i32,
    now_unix: u64,
) -> Result<JobResult, PipelineError> {
    run_with(
        asr,
        media,
        job_id,
        account,
        language,
        script,
        roman,
        seg,
        trim_params,
        quota,
        threads,
        now_unix,
        &Ext::default(),
    )
}

/// [`run`] with provider-routing hooks.
#[allow(clippy::too_many_arguments)]
pub fn run_with(
    asr: &dyn Asr,
    media: &Path,
    job_id: &str,
    account: &str,
    language: Option<&str>,
    script: OutputScript,
    roman: &RomanOptions,
    seg: &SegmentParams,
    trim_params: Option<&TrimParams>,
    quota: &Quota,
    threads: i32,
    now_unix: u64,
    ext: &Ext,
) -> Result<JobResult, PipelineError> {
    let t0 = std::time::Instant::now();
    let pcm = audio::decode_to_pcm(media).map_err(|e| PipelineError::Decode(e.to_string()))?;
    let dur = audio::duration_secs(&pcm);
    if pcm.is_empty() {
        return Err(PipelineError::Decode("no audio stream".into()));
    }
    quota
        .check(Meter::CaptionSeconds, dur)
        .map_err(|e| PipelineError::Quota(e.to_string()))?;
    if trim_params.is_some() {
        quota
            .check(Meter::TrimSeconds, dur)
            .map_err(|e| PipelineError::Quota(e.to_string()))?;
    }
    let decode_ms = t0.elapsed().as_millis() as u64;

    let t1 = std::time::Instant::now();
    let mut opts = AsrOptions {
        language: language.map(str::to_string),
        threads,
        ..Default::default()
    };
    let mut tr = asr
        .transcribe(&pcm, &opts)
        .map_err(|e| PipelineError::Asr(e.to_string()))?;
    let mut warnings = vec![];
    let mut script_retry = false;
    // Script guard: forced Indic language but output in another script.
    if let Some(l) = language.and_then(Lang::from_code) {
        let got = translit::detect_script(&tr.text());
        let roman_ok = ext.roman_direct && got == Script::Latn;
        if !tr.words.is_empty() && got != l.script() && got != Script::Other && !roman_ok {
            opts.prompt = Some(script_prompt(l).to_string());
            if let Ok(t2) = asr.transcribe(&pcm, &opts) {
                let got2 = translit::detect_script(&t2.text());
                script_retry = true;
                if got2 == l.script() {
                    tr = t2;
                } else {
                    warnings.push(format!(
                        "transcript came back in {got:?} script, expected {:?}",
                        l.script()
                    ));
                }
            }
        }
    }
    let asr_ms = t1.elapsed().as_millis() as u64;

    let t2 = std::time::Instant::now();
    let lang = Lang::from_code(&tr.language).or_else(|| language.and_then(Lang::from_code));
    let cues = segment::segment(&tr.words, seg);
    let mut roman_provider = None;
    let already_roman = ext.roman_direct && translit::detect_script(&tr.text()) == Script::Latn;
    let roman_words = match (script, lang) {
        (OutputScript::Roman | OutputScript::Both, Some(_)) if already_roman => {
            roman_provider = Some("builtin:apex".to_string());
            Some(tr.words.clone())
        }
        (OutputScript::Roman | OutputScript::Both, Some(l)) => match ext.romanizer {
            Some((f, ref label)) => {
                let (w, used) = romanize_ext(&tr.words, l, roman, f, label, &mut warnings);
                roman_provider = Some(if used {
                    label.clone()
                } else {
                    "builtin:vaakya_translit".into()
                });
                Some(w)
            }
            None => {
                roman_provider = Some("builtin:vaakya_translit".into());
                Some(segment::map_text(&tr.words, |t| {
                    translit::romanize(t, l, roman)
                }))
            }
        },
        (OutputScript::Roman | OutputScript::Both, None) => {
            warnings.push(format!(
                "roman output requested but '{}' is not an Indic language; returning native text",
                tr.language
            ));
            None
        }
        _ => None,
    };
    let cues_roman = roman_words.as_ref().map(|w| segment::segment(w, seg));
    let (main_words, main_cues) = match (&roman_words, &cues_roman, script) {
        (Some(w), Some(c), OutputScript::Roman) => (w.clone(), c.clone()),
        _ => (tr.words.clone(), cues.clone()),
    };
    let trim_plan = trim_params.map(|p| {
        let sil = vad::silence_spans(&pcm, &vad::VadParams::default());
        trim::plan(&tr.words, dur, Some(&sil), lang, p)
    });

    let rec = |meter: Meter| UsageRecord {
        job_id: job_id.to_string(),
        account: account.to_string(),
        meter,
        seconds: dur,
        billed_seconds: billed_seconds(dur),
        at_unix: now_unix,
        detail: serde_json::json!({ "asr": asr.name(), "language": tr.language }),
    };
    let mut usage = vec![rec(Meter::CaptionSeconds)];
    if roman_words.is_some() {
        usage.push(rec(Meter::TranslitSeconds));
    }
    if trim_plan.is_some() {
        usage.push(rec(Meter::TrimSeconds));
    }

    Ok(JobResult {
        srt: export::to_srt(&cues),
        srt_roman: cues_roman.as_ref().map(|c| export::to_srt(c)),
        vtt: export::to_vtt(&main_cues, Some(&main_words)),
        ass: export::to_ass(&main_cues, Some(&main_words), &AssOptions::default()),
        cues,
        cues_roman,
        roman_words,
        trim: trim_plan,
        usage,
        timings: Timings {
            decode_ms,
            asr_ms,
            post_ms: t2.elapsed().as_millis() as u64,
            asr_speed_x: dur / (asr_ms as f64 / 1000.0).max(1e-6),
            script_retry,
        },
        warnings,
        transcript: tr,
        asr_provider: Some(asr.name().to_string()),
        byok: false,
        needs_alignment: false,
        roman_provider,
    })
}
