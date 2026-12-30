//! Indic transliteration: native script -> Roman, in two styles.
//!
//! * [`RomanStyle::Colloquial`] — how people actually type Hinglish,
//!   Telugish, Tanglish… (`क्या कर रहे हो` -> `kya kar rahe ho`): ASCII only,
//!   schwa deletion, no diacritics, per-language spelling habits, plus a small
//!   lexicon of very common words.
//! * [`RomanStyle::Iso`] — strict ISO-15919-like output with diacritics, used
//!   as a measurable reference layer (cross-checked against the independent
//!   `indic_transliteration` package by an offline script, not shipped).
//!
//! The Brahmic tables are written from the Unicode block layout (all nine
//! Brahmic blocks share ISCII-derived offsets), so no third-party data table
//! is bundled. Urdu (Perso-Arabic) uses a separate heuristic module.

mod brahmic;
pub mod eval;
mod lexicon;
mod loanwords;
mod urdu;

pub use lexicon::size as lexicon_size;
pub use loanwords::{english_lexicon_size, mined_lexicon_size};

use serde::{Deserialize, Serialize};

/// Languages with Roman ("-ish") caption support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Hi,
    Mr,
    Ne,
    Bn,
    As,
    Pa,
    Gu,
    Or,
    Ta,
    Te,
    Kn,
    Ml,
    Ur,
    Sd,
    Sa,
}

impl Lang {
    pub const ALL: [Lang; 15] = [
        Lang::Hi,
        Lang::Mr,
        Lang::Ne,
        Lang::Bn,
        Lang::As,
        Lang::Pa,
        Lang::Gu,
        Lang::Or,
        Lang::Ta,
        Lang::Te,
        Lang::Kn,
        Lang::Ml,
        Lang::Ur,
        Lang::Sd,
        Lang::Sa,
    ];

    /// Parse an ISO 639-1 code (as Whisper reports it).
    pub fn from_code(code: &str) -> Option<Lang> {
        Some(match code.to_ascii_lowercase().as_str() {
            "hi" => Lang::Hi,
            "mr" => Lang::Mr,
            "ne" => Lang::Ne,
            "bn" => Lang::Bn,
            "as" => Lang::As,
            "pa" => Lang::Pa,
            "gu" => Lang::Gu,
            "or" => Lang::Or,
            "ta" => Lang::Ta,
            "te" => Lang::Te,
            "kn" => Lang::Kn,
            "ml" => Lang::Ml,
            "ur" => Lang::Ur,
            "sd" => Lang::Sd,
            "sa" => Lang::Sa,
            _ => return None,
        })
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Hi => "hi",
            Lang::Mr => "mr",
            Lang::Ne => "ne",
            Lang::Bn => "bn",
            Lang::As => "as",
            Lang::Pa => "pa",
            Lang::Gu => "gu",
            Lang::Or => "or",
            Lang::Ta => "ta",
            Lang::Te => "te",
            Lang::Kn => "kn",
            Lang::Ml => "ml",
            Lang::Ur => "ur",
            Lang::Sd => "sd",
            Lang::Sa => "sa",
        }
    }

    /// Our own neutral label for the Roman-script mode (not a competitor name).
    pub fn roman_label(self) -> String {
        format!("{} (Roman)", self.name())
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::Hi => "Hindi",
            Lang::Mr => "Marathi",
            Lang::Ne => "Nepali",
            Lang::Bn => "Bengali",
            Lang::As => "Assamese",
            Lang::Pa => "Punjabi",
            Lang::Gu => "Gujarati",
            Lang::Or => "Odia",
            Lang::Ta => "Tamil",
            Lang::Te => "Telugu",
            Lang::Kn => "Kannada",
            Lang::Ml => "Malayalam",
            Lang::Ur => "Urdu",
            Lang::Sd => "Sindhi",
            Lang::Sa => "Sanskrit",
        }
    }

    /// Native script used for this language.
    pub fn script(self) -> Script {
        match self {
            Lang::Hi | Lang::Mr | Lang::Ne | Lang::Sa => Script::Deva,
            Lang::Bn | Lang::As => Script::Beng,
            Lang::Pa => Script::Guru,
            Lang::Gu => Script::Gujr,
            Lang::Or => Script::Orya,
            Lang::Ta => Script::Taml,
            Lang::Te => Script::Telu,
            Lang::Kn => Script::Knda,
            Lang::Ml => Script::Mlym,
            Lang::Ur | Lang::Sd => Script::Arab,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Script {
    Deva,
    Beng,
    Guru,
    Gujr,
    Orya,
    Taml,
    Telu,
    Knda,
    Mlym,
    Arab,
    Latn,
    Other,
}

impl Script {
    /// First code point of the Unicode block for Brahmic scripts.
    pub fn block_base(self) -> Option<u32> {
        Some(match self {
            Script::Deva => 0x0900,
            Script::Beng => 0x0980,
            Script::Guru => 0x0A00,
            Script::Gujr => 0x0A80,
            Script::Orya => 0x0B00,
            Script::Taml => 0x0B80,
            Script::Telu => 0x0C00,
            Script::Knda => 0x0C80,
            Script::Mlym => 0x0D00,
            _ => return None,
        })
    }

    pub fn of_char(c: char) -> Script {
        let u = c as u32;
        match u {
            0x0900..=0x097F => Script::Deva,
            0x0980..=0x09FF => Script::Beng,
            0x0A00..=0x0A7F => Script::Guru,
            0x0A80..=0x0AFF => Script::Gujr,
            0x0B00..=0x0B7F => Script::Orya,
            0x0B80..=0x0BFF => Script::Taml,
            0x0C00..=0x0C7F => Script::Telu,
            0x0C80..=0x0CFF => Script::Knda,
            0x0D00..=0x0D7F => Script::Mlym,
            0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => Script::Arab,
            _ if c.is_ascii_alphabetic() => Script::Latn,
            _ => Script::Other,
        }
    }
}

/// Majority script of a string (ignoring spaces/punctuation).
pub fn detect_script(text: &str) -> Script {
    use std::collections::HashMap;
    let mut counts: HashMap<Script, usize> = HashMap::new();
    for c in text.chars() {
        let s = Script::of_char(c);
        if s != Script::Other {
            *counts.entry(s).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(s, _)| s)
        .unwrap_or(Script::Other)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RomanStyle {
    /// Everyday "Hinglish"-style spelling, ASCII only.
    #[default]
    Colloquial,
    /// ISO-15919-like with diacritics.
    Iso,
}

/// How to spell long vowels in colloquial mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LongVowels {
    /// Language default (see [`LangRules`]).
    Auto,
    /// Always single letters (`kam`, `nahi`).
    Single,
    /// Double in the first syllable (`kaam`, `teen`).
    Double,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RomanOptions {
    pub style: RomanStyle,
    pub long_vowels: LongVowels,
    /// Use the common-word lexicon (colloquial only).
    pub lexicon: bool,
    /// Spell English loanwords the English way (`वीडियो` → `video`,
    /// colloquial only). See `loanwords.rs`.
    pub english_loanwords: bool,
}

impl Default for RomanOptions {
    fn default() -> Self {
        Self {
            style: RomanStyle::Colloquial,
            long_vowels: LongVowels::Auto,
            lexicon: true,
            english_loanwords: true,
        }
    }
}

/// Transliterate `text` (any mix of the language's native script, Latin,
/// digits and punctuation) into Roman script. Latin runs pass through.
pub fn romanize(text: &str, lang: Lang, opts: &RomanOptions) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut run = String::new();
    let mut run_script = Script::Other;
    let flush = |run: &mut String, sc: Script, out: &mut String| {
        if run.is_empty() {
            return;
        }
        match sc {
            Script::Arab => out.push_str(&urdu::romanize_word(run, lang, opts)),
            s if s.block_base().is_some() => {
                out.push_str(&brahmic::romanize_word(run, s, lang, opts))
            }
            _ => out.push_str(run),
        }
        run.clear();
    };
    for c in text.chars() {
        let sc = Script::of_char(c);
        let is_word_char = (sc != Script::Other && sc != Script::Latn) || is_combining_in_block(c);
        if is_word_char {
            let sc = if sc == Script::Other { run_script } else { sc };
            if !run.is_empty() && sc != run_script {
                flush(&mut run, run_script, &mut out);
            }
            run_script = sc;
            run.push(c);
        } else {
            flush(&mut run, run_script, &mut out);
            out.push(map_punct(c));
        }
    }
    flush(&mut run, run_script, &mut out);
    out
}

fn is_combining_in_block(c: char) -> bool {
    // ZWJ / ZWNJ appear inside Indic words (Malayalam, Hindi).
    matches!(c, '\u{200C}' | '\u{200D}')
}

fn map_punct(c: char) -> char {
    match c {
        '\u{0964}' | '\u{0965}' | '\u{06D4}' => '.',
        '\u{060C}' => ',',
        '\u{061F}' => '?',
        '\u{066B}' => '.',
        _ => c,
    }
}

/// Romanize each word of a word list in place-preserving order (for
/// word-timed captions). Returns one Roman string per input word.
pub fn romanize_words(words: &[&str], lang: Lang, opts: &RomanOptions) -> Vec<String> {
    words.iter().map(|w| romanize(w, lang, opts)).collect()
}

/// Convert Brahmic text from one Brahmic script to another by block offset
/// (e.g. Devanagari -> Gurmukhi). Lossy where the target lacks a letter
/// (Tamil); unknown code points pass through.
pub fn convert_script(text: &str, to: Script) -> String {
    let Some(to_base) = to.block_base() else {
        return text.to_string();
    };
    text.chars()
        .map(|c| {
            let from = Script::of_char(c);
            match from.block_base() {
                Some(b) if from != to => {
                    let off = c as u32 - b;
                    char::from_u32(to_base + off)
                        .filter(|nc| brahmic::is_assigned(*nc))
                        .unwrap_or(c)
                }
                _ => c,
            }
        })
        .collect()
}

/// Per-language colloquial spelling habits.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LangRules {
    pub delete_final_schwa: bool,
    pub delete_medial_schwa: bool,
    pub inherent_o: bool,
    pub double_long: bool,
    pub dravidian: bool,
}

impl LangRules {
    pub(crate) fn for_lang(l: Lang) -> Self {
        let base = LangRules {
            delete_final_schwa: false,
            delete_medial_schwa: false,
            inherent_o: false,
            double_long: false,
            dravidian: false,
        };
        match l {
            Lang::Hi | Lang::Ne | Lang::Ur | Lang::Sd => LangRules {
                delete_final_schwa: true,
                delete_medial_schwa: true,
                double_long: true,
                ..base
            },
            Lang::Pa => LangRules {
                delete_final_schwa: true,
                delete_medial_schwa: true,
                double_long: true,
                ..base
            },
            Lang::Mr | Lang::Gu => LangRules {
                delete_final_schwa: true,
                delete_medial_schwa: true,
                ..base
            },
            Lang::Bn | Lang::As => LangRules {
                delete_final_schwa: true,
                delete_medial_schwa: true,
                inherent_o: true,
                ..base
            },
            Lang::Or | Lang::Sa => base,
            Lang::Ta | Lang::Kn => LangRules {
                double_long: true,
                dravidian: true,
                ..base
            },
            Lang::Te | Lang::Ml => LangRules {
                dravidian: true,
                ..base
            },
        }
    }
}

#[cfg(test)]
mod tests;
