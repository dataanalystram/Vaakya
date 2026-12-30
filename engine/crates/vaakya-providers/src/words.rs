//! Word-time helpers and prompts shared by the adapters.

use crate::{ProviderError, TextRequest, TextTask};
use vaakya_core::Word;

/// Spreads the words of `text` over `[start, end)` in proportion to their
/// character length. Used when a provider returns only segment times; the
/// result is flagged `needs_alignment`.
pub fn spread_words(text: &str, start: f64, end: f64) -> Vec<Word> {
    let toks: Vec<&str> = text.split_whitespace().collect();
    if toks.is_empty() {
        return vec![];
    }
    let total: usize = toks.iter().map(|t| t.chars().count().max(1)).sum();
    let span = (end - start).max(0.0);
    let mut t = start;
    let mut out = Vec::with_capacity(toks.len());
    for tok in toks {
        let d = span * tok.chars().count().max(1) as f64 / total as f64;
        let mut w = Word::new(tok, t, t + d);
        w.prob = 0.5;
        out.push(w);
        t += d;
    }
    if let Some(last) = out.last_mut() {
        last.end = end.max(last.start);
    }
    out
}

/// Seconds from a JSON number (or numeric string).
pub fn num(v: &serde_json::Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

/// Base language code: "hi-IN" → "hi", "en_us" → "en", "hindi" → "hi".
pub fn base_lang(code: &str) -> String {
    let c = code.trim().to_ascii_lowercase();
    let full = match c.as_str() {
        "english" => "en",
        "hindi" => "hi",
        "tamil" => "ta",
        "telugu" => "te",
        "bengali" | "bangla" => "bn",
        "marathi" => "mr",
        "gujarati" => "gu",
        "kannada" => "kn",
        "malayalam" => "ml",
        "punjabi" => "pa",
        "odia" | "oriya" => "or",
        "urdu" => "ur",
        "spanish" => "es",
        "french" => "fr",
        "german" => "de",
        "arabic" => "ar",
        "portuguese" => "pt",
        "japanese" => "ja",
        "chinese" => "zh",
        "russian" => "ru",
        _ => "",
    };
    if !full.is_empty() {
        return full.to_string();
    }
    c.split(['-', '_']).next().unwrap_or("").to_string()
}

pub fn lang_name(code: &str) -> String {
    if let Some(l) = vaakya_core::translit::Lang::from_code(code) {
        return l.name().to_string();
    }
    match code {
        "en" => "English",
        "es" => "Spanish",
        "fr" => "French",
        "de" => "German",
        "ar" => "Arabic",
        "pt" => "Portuguese",
        "ja" => "Japanese",
        "zh" => "Chinese",
        "ru" => "Russian",
        "it" => "Italian",
        "ko" => "Korean",
        "id" => "Indonesian",
        "tr" => "Turkish",
        _ => code,
    }
    .to_string()
}

/// System + user prompt for a caption text task. The model must answer with
/// a JSON array of strings, one per input line, in order.
pub fn text_task_prompt(req: &TextRequest) -> (String, String) {
    let src = lang_name(req.source_lang);
    let what = match req.task {
        TextTask::Polish => format!(
            "You clean up {src} video captions produced by speech recognition. Fix punctuation, casing and obvious mis-hearings. Keep the speaker's words, language, script and slang; do not paraphrase, summarise or translate."
        ),
        TextTask::Translate => format!(
            "You translate {src} video captions into {}. Keep each line short and natural for subtitles.",
            lang_name(req.target_lang.unwrap_or("en"))
        ),
        TextTask::TransliterateRoman => format!(
            "You rewrite {src} video captions in Roman (Latin) script the way people type it in chats (e.g. Hinglish). Do not translate; keep English words as English; one output word per input word where possible."
        ),
    };
    let system = format!(
        "{what}\nAnswer with ONLY a JSON array of strings with exactly {} items, item i being the result for input line i. No commentary.",
        req.lines.len()
    );
    let user = serde_json::to_string(req.lines).expect("json");
    (system, user)
}

/// Parses a model answer into exactly `n` lines.
pub fn parse_line_array(provider: &str, out: &str, n: usize) -> Result<Vec<String>, ProviderError> {
    let s = out.trim();
    let (a, b) = (s.find('['), s.rfind(']'));
    let body = match (a, b) {
        (Some(a), Some(b)) if b > a => &s[a..=b],
        _ => return Err(ProviderError::parse(provider, "answer has no JSON array")),
    };
    let v: Vec<String> = serde_json::from_str(body).map_err(|e| {
        ProviderError::parse(provider, format!("answer is not a string array: {e}"))
    })?;
    if v.len() != n {
        return Err(ProviderError::parse(
            provider,
            format!("expected {n} lines, got {}", v.len()),
        ));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_is_monotonic_and_covers_span() {
        let w = spread_words("aa bbbb c", 1.0, 3.0);
        assert_eq!(w.len(), 3);
        assert_eq!(w[0].start, 1.0);
        assert_eq!(w[2].end, 3.0);
        assert!(w.windows(2).all(|p| p[0].end <= p[1].start + 1e-9));
        assert!(spread_words("   ", 0.0, 1.0).is_empty());
    }

    #[test]
    fn langs() {
        assert_eq!(base_lang("hi-IN"), "hi");
        assert_eq!(base_lang("Hindi"), "hi");
        assert_eq!(base_lang("en_us"), "en");
    }

    #[test]
    fn line_array() {
        assert_eq!(
            parse_line_array("x", "```json\n[\"a\",\"b\"]\n```", 2).unwrap(),
            vec!["a", "b"]
        );
        assert!(parse_line_array("x", "[\"a\"]", 2).is_err());
        assert!(parse_line_array("x", "sorry", 1).is_err());
    }
}
