//! Brahmic-script (Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil,
//! Telugu, Kannada, Malayalam) parser and renderer.
//!
//! All nine Unicode blocks share the ISCII-derived layout, so letters are
//! handled by their offset from the block base.

use super::lexicon;
use super::{Lang, LangRules, LongVowels, RomanOptions, RomanStyle, Script};

// ---- offsets (relative to block base) ----
const CANDRABINDU: u32 = 0x01;
const ANUSVARA: u32 = 0x02;
const VISARGA: u32 = 0x03;
const NUKTA: u32 = 0x3C;
const AVAGRAHA: u32 = 0x3D;
const VIRAMA: u32 = 0x4D;
const GURU_TIPPI: u32 = 0x70;
const GURU_ADDAK: u32 = 0x71;
const GURU_IRI: u32 = 0x72;
const GURU_URA: u32 = 0x73;

// consonant offsets used by rules
const K: u32 = 0x15;
const KH: u32 = 0x16;
const G: u32 = 0x17;
const GH: u32 = 0x18;
const NG: u32 = 0x19;
const C: u32 = 0x1A;
const CH: u32 = 0x1B;
const J: u32 = 0x1C;
const JH: u32 = 0x1D;
const NY: u32 = 0x1E;
const TT: u32 = 0x1F;
const TTH: u32 = 0x20;
const DD: u32 = 0x21;
const DDH: u32 = 0x22;
const NN: u32 = 0x23;
const T: u32 = 0x24;
const TH: u32 = 0x25;
const D: u32 = 0x26;
const DH: u32 = 0x27;
const N: u32 = 0x28;
const NNN: u32 = 0x29;
const P: u32 = 0x2A;
const PH: u32 = 0x2B;
const B: u32 = 0x2C;
const BH: u32 = 0x2D;
const M: u32 = 0x2E;
const Y: u32 = 0x2F;
const R: u32 = 0x30;
const RR: u32 = 0x31;
const V: u32 = 0x35;

/// Vowel ids are the offsets of the independent vowels.
const VA: u32 = 0x05;
const VAA: u32 = 0x06;
const VI: u32 = 0x07;
const VII: u32 = 0x08;
const VU: u32 = 0x09;
const VUU: u32 = 0x0A;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Cons {
    off: u32,
    nukta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Vow {
    Inherent,
    /// Inherent vowel removed by schwa deletion.
    Dropped,
    /// Explicit virama: no vowel.
    Null,
    /// Malayalam chillu / Bengali khanda-ta: final consonant, never epenthetic.
    Chillu,
    Explicit(u32),
}

#[derive(Debug, Clone, PartialEq)]
struct Syl {
    onset: Vec<Cons>,
    vowel: Vow,
    nasal: Option<u32>,
    visarga: bool,
}

pub(crate) fn is_assigned(c: char) -> bool {
    let s = Script::of_char(c);
    let Some(base) = s.block_base() else {
        return false;
    };
    let off = c as u32 - base;
    is_consonant(off)
        || vowel_of_sign(off).is_some()
        || is_indep_vowel(off)
        || off <= 3
        || off == VIRAMA
        || (0x66..=0x6F).contains(&off)
}

fn is_consonant(off: u32) -> bool {
    (0x15..=0x39).contains(&off) || (0x58..=0x5F).contains(&off)
}

fn is_indep_vowel(off: u32) -> bool {
    (0x05..=0x14).contains(&off) || off == 0x60 || off == 0x61
}

/// Map a dependent vowel sign to its independent-vowel id.
fn vowel_of_sign(off: u32) -> Option<u32> {
    Some(match off {
        0x3E => 0x06,
        0x3F => 0x07,
        0x40 => 0x08,
        0x41 => 0x09,
        0x42 => 0x0A,
        0x43 => 0x0B,
        0x44 => 0x60,
        0x45 => 0x0D,
        0x46 => 0x0E,
        0x47 => 0x0F,
        0x48 => 0x10,
        0x49 => 0x11,
        0x4A => 0x12,
        0x4B => 0x13,
        0x4C | 0x57 => 0x14,
        0x62 => 0x0C,
        0x63 => 0x61,
        _ => return None,
    })
}

/// Precomposed nukta letters -> (base consonant, nukta).
fn split_nukta(script: Script, off: u32) -> Cons {
    let base = match (script, off) {
        (_, 0x58) => K,
        (_, 0x59) => KH,
        (_, 0x5A) => G,
        (_, 0x5B) => J,
        (Script::Guru, 0x5C) => RR, // Gurmukhi ੜ
        (_, 0x5C) => DD,
        (_, 0x5D) => DDH,
        (_, 0x5E) => PH,
        (_, 0x5F) => Y,
        _ => off,
    };
    Cons {
        off: base,
        nukta: base != off,
    }
}

#[derive(Debug)]
enum Piece {
    Word(Vec<Syl>),
    Text(String),
}

/// Parse one run of a single Brahmic script into words and pass-through text.
fn parse(run: &str, script: Script) -> Vec<Piece> {
    let base = script.block_base().unwrap_or(0);
    let mut pieces = vec![];
    let mut syls: Vec<Syl> = vec![];
    let mut open_cluster = false;
    let mut geminate_next = false;

    let flush = |syls: &mut Vec<Syl>, pieces: &mut Vec<Piece>| {
        if !syls.is_empty() {
            pieces.push(Piece::Word(std::mem::take(syls)));
        }
    };

    for ch in run.chars() {
        if ch == '\u{200C}' || ch == '\u{200D}' {
            continue;
        }
        let u = ch as u32;
        if Script::of_char(ch) != script {
            flush(&mut syls, &mut pieces);
            pieces.push(Piece::Text(ch.to_string()));
            continue;
        }
        let off = u - base;

        // Script specials first.
        match (script, off) {
            (Script::Guru, GURU_TIPPI) => {
                if let Some(s) = syls.last_mut() {
                    s.nasal = Some(ANUSVARA);
                }
                continue;
            }
            (Script::Guru, GURU_ADDAK) => {
                geminate_next = true;
                continue;
            }
            (Script::Guru, GURU_IRI) | (Script::Guru, GURU_URA) => {
                syls.push(Syl {
                    onset: vec![],
                    vowel: Vow::Explicit(if off == GURU_IRI { VI } else { VU }),
                    nasal: None,
                    visarga: false,
                });
                open_cluster = false;
                continue;
            }
            (Script::Beng, 0x4E) => {
                // khanda ta: t with no vowel
                syls.push(Syl {
                    onset: vec![Cons {
                        off: T,
                        nukta: false,
                    }],
                    vowel: Vow::Chillu,
                    nasal: None,
                    visarga: false,
                });
                open_cluster = false;
                continue;
            }
            (Script::Beng, 0x70) => {
                push_cons(
                    &mut syls,
                    &mut open_cluster,
                    Cons {
                        off: R,
                        nukta: false,
                    },
                    false,
                );
                continue;
            }
            (Script::Beng, 0x71) | (Script::Orya, 0x71) => {
                push_cons(
                    &mut syls,
                    &mut open_cluster,
                    Cons {
                        off: V,
                        nukta: false,
                    },
                    false,
                );
                continue;
            }
            (Script::Mlym, 0x7A..=0x7F) | (Script::Mlym, 0x54..=0x56) => {
                let c = match off {
                    0x7A => NN,
                    0x7B => N,
                    0x7C => R,
                    0x7D => 0x32,
                    0x7E => 0x33,
                    0x7F => K,
                    0x54 => M,
                    0x55 => Y,
                    _ => 0x34,
                };
                push_cons(
                    &mut syls,
                    &mut open_cluster,
                    Cons {
                        off: c,
                        nukta: false,
                    },
                    false,
                );
                if let Some(s) = syls.last_mut() {
                    s.vowel = Vow::Chillu;
                }
                open_cluster = false;
                continue;
            }
            (Script::Taml, 0x03) => {
                // aytham
                syls.push(Syl {
                    onset: vec![],
                    vowel: Vow::Null,
                    nasal: None,
                    visarga: true,
                });
                continue;
            }
            _ => {}
        }

        if is_consonant(off) {
            let c = split_nukta(script, off);
            push_cons(&mut syls, &mut open_cluster, c, geminate_next);
            geminate_next = false;
        } else if off == NUKTA {
            if let Some(c) = syls.last_mut().and_then(|s| s.onset.last_mut()) {
                c.nukta = true;
            }
        } else if let Some(v) = vowel_of_sign(off) {
            if let Some(s) = syls.last_mut() {
                s.vowel = Vow::Explicit(v);
            } else {
                syls.push(Syl {
                    onset: vec![],
                    vowel: Vow::Explicit(v),
                    nasal: None,
                    visarga: false,
                });
            }
            open_cluster = false;
        } else if off == VIRAMA {
            if let Some(s) = syls.last_mut() {
                s.vowel = Vow::Null;
            }
            open_cluster = true;
        } else if is_indep_vowel(off) {
            syls.push(Syl {
                onset: vec![],
                vowel: Vow::Explicit(off),
                nasal: None,
                visarga: false,
            });
            open_cluster = false;
        } else if off == ANUSVARA || off == CANDRABINDU {
            if let Some(s) = syls.last_mut() {
                s.nasal = Some(off);
            }
        } else if off == VISARGA {
            if let Some(s) = syls.last_mut() {
                s.visarga = true;
            }
        } else if off == AVAGRAHA {
            // silent
        } else if (0x66..=0x6F).contains(&off) {
            flush(&mut syls, &mut pieces);
            let d = char::from_digit(off - 0x66, 10).unwrap_or('?');
            pieces.push(Piece::Text(d.to_string()));
        } else if off == 0x50 && script == Script::Deva {
            flush(&mut syls, &mut pieces);
            pieces.push(Piece::Text("om".into()));
        } else {
            flush(&mut syls, &mut pieces);
            let t = match off {
                0x64 | 0x65 => ".".to_string(),
                _ => ch.to_string(),
            };
            pieces.push(Piece::Text(t));
        }
    }
    flush(&mut syls, &mut pieces);
    pieces
}

fn push_cons(syls: &mut Vec<Syl>, open_cluster: &mut bool, c: Cons, geminate: bool) {
    if *open_cluster {
        if let Some(s) = syls.last_mut() {
            if geminate {
                s.onset.push(c);
            }
            s.onset.push(c);
            s.vowel = Vow::Inherent;
            *open_cluster = false;
            return;
        }
    }
    let mut onset = vec![c];
    if geminate {
        onset.insert(0, c);
    }
    syls.push(Syl {
        onset,
        vowel: Vow::Inherent,
        nasal: None,
        visarga: false,
    });
    *open_cluster = false;
}

fn has_vowel(v: Vow) -> bool {
    matches!(v, Vow::Inherent | Vow::Explicit(_))
}

fn apply_schwa_deletion(syls: &mut [Syl], r: &LangRules) {
    let n = syls.len();
    if n >= 2 && r.delete_final_schwa {
        let last = &syls[n - 1];
        let keep_cluster = last.onset.len() >= 2
            && matches!(
                last.onset.last().map(|c| c.off),
                Some(R) | Some(Y) | Some(V)
            );
        if last.vowel == Vow::Inherent && last.nasal.is_none() && !last.visarga && !keep_cluster {
            syls[n - 1].vowel = Vow::Dropped;
        }
    }
    if r.delete_medial_schwa && n >= 3 {
        for i in (1..n - 1).rev() {
            let s = &syls[i];
            if s.vowel != Vow::Inherent || s.onset.len() != 1 || s.nasal.is_some() || s.visarga {
                continue;
            }
            let p = &syls[i - 1];
            let prev_ok = has_vowel(p.vowel) && p.nasal.is_none() && !p.visarga;
            let next = &syls[i + 1];
            let next_ok = next.onset.len() == 1 && has_vowel(next.vowel);
            if prev_ok && next_ok {
                syls[i].vowel = Vow::Dropped;
            }
        }
    }
}

/// Romanize one run of a Brahmic script.
pub(crate) fn romanize_word(run: &str, script: Script, lang: Lang, opts: &RomanOptions) -> String {
    let mut out = String::new();
    // whole-word lexicon (colloquial only)
    for piece in split_keep(run, script) {
        match piece {
            Ok(word) => {
                if opts.style == RomanStyle::Colloquial && opts.english_loanwords {
                    let plain = RomanOptions {
                        english_loanwords: false,
                        ..opts.clone()
                    };
                    if let Some(en) = super::loanwords::english_for(&word, lang, |suf| {
                        romanize_word(suf, script, lang, &plain)
                    }) {
                        out.push_str(&en);
                        continue;
                    }
                }
                if opts.style == RomanStyle::Colloquial && opts.lexicon {
                    if let Some(hit) = lexicon::lookup(lang, &word) {
                        out.push_str(hit);
                        continue;
                    }
                }
                for p in parse(&word, script) {
                    match p {
                        Piece::Text(t) => out.push_str(&t),
                        Piece::Word(mut syls) => match opts.style {
                            RomanStyle::Iso => out.push_str(&render_iso(&syls)),
                            RomanStyle::Colloquial => {
                                let mut rules = LangRules::for_lang(lang);
                                match opts.long_vowels {
                                    LongVowels::Auto => {}
                                    LongVowels::Single => rules.double_long = false,
                                    LongVowels::Double => rules.double_long = true,
                                }
                                apply_schwa_deletion(&mut syls, &rules);
                                out.push_str(&render_colloquial(&syls, lang, &rules));
                            }
                        },
                    }
                }
            }
            Err(t) => out.push_str(&t),
        }
    }
    out
}

/// Split a run into words of the script (Ok) and other text (Err), so the
/// lexicon can match whole words.
fn split_keep(run: &str, script: Script) -> Vec<Result<String, String>> {
    let base = script.block_base().unwrap_or(0);
    let mut v = vec![];
    let mut cur = String::new();
    for ch in run.chars() {
        let in_word = Script::of_char(ch) == script && {
            let off = ch as u32 - base;
            !(0x64..=0x6F).contains(&off)
        } || ch == '\u{200C}'
            || ch == '\u{200D}';
        if in_word {
            cur.push(ch);
        } else {
            if !cur.is_empty() {
                v.push(Ok(std::mem::take(&mut cur)));
            }
            v.push(Err(ch.to_string()));
        }
    }
    if !cur.is_empty() {
        v.push(Ok(cur));
    }
    // digits/danda go through the parser for mapping
    v.into_iter()
        .map(|r| match r {
            Err(t) if t.chars().all(|c| Script::of_char(c) == script) => Ok(t),
            other => other,
        })
        .collect()
}

// ---------------- ISO-like rendering ----------------

fn iso_cons(c: Cons) -> &'static str {
    if c.nukta {
        return match c.off {
            K => "q",
            KH => "k͟h",
            G => "ġ",
            J => "z",
            DD => "ṛ",
            DDH => "ṛh",
            PH => "f",
            Y => "ẏ",
            RR => "ṟ",
            _ => iso_cons(Cons {
                off: c.off,
                nukta: false,
            }),
        };
    }
    match c.off {
        0x15 => "k",
        0x16 => "kh",
        0x17 => "g",
        0x18 => "gh",
        0x19 => "ṅ",
        0x1A => "c",
        0x1B => "ch",
        0x1C => "j",
        0x1D => "jh",
        0x1E => "ñ",
        0x1F => "ṭ",
        0x20 => "ṭh",
        0x21 => "ḍ",
        0x22 => "ḍh",
        0x23 => "ṇ",
        0x24 => "t",
        0x25 => "th",
        0x26 => "d",
        0x27 => "dh",
        0x28 => "n",
        0x29 => "ṉ",
        0x2A => "p",
        0x2B => "ph",
        0x2C => "b",
        0x2D => "bh",
        0x2E => "m",
        0x2F => "y",
        0x30 => "r",
        0x31 => "ṟ",
        0x32 => "l",
        0x33 => "ḷ",
        0x34 => "ḻ",
        0x35 => "v",
        0x36 => "ś",
        0x37 => "ṣ",
        0x38 => "s",
        0x39 => "h",
        _ => "?",
    }
}

fn iso_vowel(v: u32) -> &'static str {
    match v {
        0x05 => "a",
        0x06 => "ā",
        0x07 => "i",
        0x08 => "ī",
        0x09 => "u",
        0x0A => "ū",
        0x0B => "r̥",
        0x60 => "r̥̄",
        0x0C => "l̥",
        0x61 => "l̥̄",
        0x0D => "ê",
        0x0E => "e",
        0x0F => "ē",
        0x10 => "ai",
        0x11 => "ô",
        0x12 => "o",
        0x13 => "ō",
        0x14 => "au",
        _ => "",
    }
}

fn render_iso(syls: &[Syl]) -> String {
    let mut s = String::new();
    for (i, y) in syls.iter().enumerate() {
        for c in &y.onset {
            s.push_str(iso_cons(*c));
        }
        match y.vowel {
            Vow::Inherent | Vow::Dropped => {
                // ISO separates a+i / a+u that would read as a diphthong
                s.push('a');
                if let Some(next) = syls.get(i + 1) {
                    if next.onset.is_empty()
                        && matches!(next.vowel, Vow::Explicit(0x07) | Vow::Explicit(0x09))
                    {
                        s.push(':');
                    }
                }
            }
            Vow::Null | Vow::Chillu => {}
            Vow::Explicit(v) => s.push_str(iso_vowel(v)),
        }
        match y.nasal {
            Some(ANUSVARA) => s.push('ṁ'),
            Some(_) => s.push_str("m̐"),
            None => {}
        }
        if y.visarga {
            s.push('ḥ');
        }
    }
    s
}

// ---------------- colloquial rendering ----------------

fn aspirate_base(off: u32) -> Option<u32> {
    Some(match off {
        KH => K,
        GH => G,
        CH => C,
        JH => J,
        TTH => TT,
        DDH => DD,
        TH => T,
        DH => D,
        PH => P,
        BH => B,
        _ => return None,
    })
}

fn is_nasal_cons(off: u32) -> bool {
    matches!(off, NG | NY | NN | N | NNN | M)
}

/// Default colloquial letters for a consonant (language independent).
fn base_cons(c: Cons, lang: Lang) -> &'static str {
    if c.nukta {
        return match c.off {
            K => "k",
            KH => "kh",
            G => "g",
            J => "z",
            DD => "d",
            DDH => "dh",
            PH => "f",
            Y => "y",
            RR => "r",
            _ => base_cons(
                Cons {
                    off: c.off,
                    nukta: false,
                },
                lang,
            ),
        };
    }
    let bengali = matches!(lang, Lang::Bn | Lang::As);
    match c.off {
        K => "k",
        KH => "kh",
        G => "g",
        GH => "gh",
        NG => "n",
        C => "ch",
        CH => "ch",
        J => "j",
        JH => "jh",
        NY => "ny",
        TT => "t",
        TTH => "th",
        DD => "d",
        DDH => "dh",
        NN => "n",
        T => "t",
        TH => "th",
        D => "d",
        DH => "dh",
        N => "n",
        NNN => "n",
        P => "p",
        PH => "ph",
        B => "b",
        BH => "bh",
        M => "m",
        Y => "y",
        R => "r",
        RR => "r",
        0x32 => "l",
        0x33 => "l",
        0x34 => "zh",
        V if bengali => "b",
        V => "v",
        0x36 => "sh",
        0x37 => "sh",
        0x38 => "s",
        0x39 => "h",
        _ => "",
    }
}

struct Ctx {
    word_initial: bool,
    after_vowel: bool,
    prev_cons: Option<Cons>,
    prev_nasal_mark: bool,
}

fn cons_colloquial(c: Cons, lang: Lang, ctx: &Ctx) -> String {
    let prev = ctx.prev_cons.map(|p| p.off);
    let geminate = prev == Some(c.off);
    let after_nasal = prev.is_some_and(is_nasal_cons) || ctx.prev_nasal_mark;
    let intervocalic = ctx.after_vowel && prev.is_none() && !ctx.word_initial;

    if matches!(lang, Lang::Hi | Lang::Mr | Lang::Ne | Lang::Gu | Lang::Pa)
        && c.off == V
        && prev.is_some()
        && !geminate
    {
        return "w".into(); // स्वागत -> swagat
    }
    if c.nukta {
        return base_cons(c, lang).into();
    }
    match lang {
        Lang::Ta => match c.off {
            K if geminate => "k".into(),
            K if after_nasal || intervocalic => "g".into(),
            C if geminate => "ch".into(),
            C if prev == Some(NY) => "j".into(),
            C => "s".into(),
            TT if geminate => "t".into(),
            TT if after_nasal || intervocalic => "d".into(),
            T if geminate => "th".into(),
            T if after_nasal || intervocalic => "dh".into(),
            T => "th".into(),
            P if after_nasal => "b".into(),
            RR if prev == Some(NNN) || prev == Some(N) => "dr".into(),
            NY => "nj".into(),
            _ => base_cons(c, lang).into(),
        },
        Lang::Ml => match c.off {
            RR if prev == Some(N) || prev == Some(NNN) || geminate => "t".into(),
            T => "th".into(),
            NY => "nj".into(),
            _ => base_cons(c, lang).into(),
        },
        Lang::Bn | Lang::As if c.off == Y && prev.is_none() => "j".into(),
        Lang::Te | Lang::Kn => match c.off {
            T if geminate => "t".into(),
            T => "th".into(),
            _ => base_cons(c, lang).into(),
        },
        _ => base_cons(c, lang).into(),
    }
}

fn render_onset(
    onset: &[Cons],
    lang: Lang,
    word_initial: bool,
    after_vowel: bool,
    prev_nasal_mark: bool,
) -> String {
    let hindi_belt = matches!(
        lang,
        Lang::Hi | Lang::Mr | Lang::Ne | Lang::Gu | Lang::Pa | Lang::Sa
    );
    let mut pieces: Vec<String> = Vec::with_capacity(onset.len());
    for (i, c) in onset.iter().enumerate() {
        let prev = if i == 0 { None } else { Some(onset[i - 1]) };
        let ctx = Ctx {
            word_initial: word_initial && i == 0,
            after_vowel: after_vowel && i == 0,
            prev_cons: prev,
            prev_nasal_mark: prev_nasal_mark && i == 0,
        };
        let piece = cons_colloquial(*c, lang, &ctx);
        if let Some(p) = prev {
            // ज्ञ -> gy
            if hindi_belt && p.off == J && c.off == NY {
                if let Some(last) = pieces.last_mut() {
                    *last = "g".into();
                }
                pieces.push("y".into());
                continue;
            }
            // Tamil ற்ற -> tr
            if lang == Lang::Ta && p.off == RR && c.off == RR {
                if let Some(last) = pieces.last_mut() {
                    *last = "t".into();
                }
                pieces.push("r".into());
                continue;
            }
            // gemination, incl. aspirated (c+ch -> cch, t+th -> tth)
            // Punjabi: everyday Roman spelling ignores addak gemination
            if lang == Lang::Pa && p.off == c.off {
                continue;
            }
            let same = p.off == c.off || aspirate_base(c.off) == Some(p.off);
            if same && !p.nukta && !c.nukta {
                if let (Some(last), Some(first)) = (pieces.last_mut(), piece.chars().next()) {
                    *last = first.to_string();
                }
            }
        }
        pieces.push(piece);
    }
    pieces.concat()
}

/// Where a long vowel sits, for the doubling decision.
struct VPos {
    first: bool,
    closed: bool,
    independent: bool,
    final_nasal: bool,
}

fn vowel_colloquial(v: u32, pos: &VPos, r: &LangRules) -> &'static str {
    let doubled = r.double_long
        && pos.first
        && (r.dravidian || pos.closed || pos.independent || pos.final_nasal);
    match v {
        VA => {
            if r.inherent_o {
                "o"
            } else {
                "a"
            }
        }
        VAA => {
            if doubled {
                "aa"
            } else {
                "a"
            }
        }
        VI => "i",
        VII => {
            if doubled {
                "ee"
            } else {
                "i"
            }
        }
        VU => "u",
        VUU => {
            if doubled {
                "oo"
            } else {
                "u"
            }
        }
        0x0B | 0x60 => "ri",
        0x0C | 0x61 => "li",
        0x0D..=0x0F => "e",
        0x10 => "ai",
        0x11..=0x13 => "o",
        0x14 => "au",
        _ => "",
    }
}

fn render_colloquial(syls: &[Syl], lang: Lang, r: &LangRules) -> String {
    let mut s = String::new();
    let n = syls.len();
    let mut after_vowel = false;
    let mut prev_nasal = false;
    for (i, y) in syls.iter().enumerate() {
        let final_syl = i + 1 == n;
        s.push_str(&render_onset(
            &y.onset,
            lang,
            i == 0,
            after_vowel,
            prev_nasal,
        ));
        let next_first = syls
            .get(i + 1)
            .and_then(|nx| nx.onset.first())
            .map(|c| c.off);
        match y.vowel {
            Vow::Inherent => {
                s.push(if r.inherent_o && !final_syl { 'o' } else { 'a' });
                after_vowel = true;
            }
            Vow::Dropped => after_vowel = false,
            Vow::Null => {
                // Malayalam word-final virama is pronounced as a short u
                if final_syl && lang == Lang::Ml && !y.onset.is_empty() {
                    s.push('u');
                    after_vowel = true;
                } else {
                    after_vowel = false;
                }
            }
            Vow::Chillu => after_vowel = false,
            Vow::Explicit(v) => {
                let closed = match syls.get(i + 1) {
                    Some(nx) => {
                        matches!(nx.vowel, Vow::Dropped | Vow::Null | Vow::Chillu)
                            || nx.onset.len() >= 2
                    }
                    None => false,
                };
                let pos = VPos {
                    first: i == 0,
                    closed,
                    independent: y.onset.is_empty(),
                    final_nasal: final_syl && y.nasal.is_some(),
                };
                s.push_str(vowel_colloquial(v, &pos, r));
                after_vowel = true;
            }
        }
        prev_nasal = false;
        let silent_nasal = lang == Lang::Gu && final_syl;
        if y.nasal.is_some() && !silent_nasal {
            let labial = matches!(
                next_first,
                Some(P) | Some(PH) | Some(B) | Some(BH) | Some(M)
            );
            let piece = if matches!(lang, Lang::Bn | Lang::As) && y.nasal == Some(ANUSVARA) {
                "ng"
            } else if labial || (final_syl && r.dravidian) {
                "m"
            } else {
                "n"
            };
            s.push_str(piece);
            prev_nasal = true;
            after_vowel = false;
        }
        if y.visarga {
            s.push('h');
            after_vowel = false;
        }
    }
    tidy(&s)
}

/// Collapse letter runs longer than two ("ttth" -> "tth").
fn tidy(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = '\0';
    let mut run = 0;
    for c in s.chars() {
        if c == last {
            run += 1;
        } else {
            run = 1;
            last = c;
        }
        if run <= 2 {
            out.push(c);
        }
    }
    out
}
