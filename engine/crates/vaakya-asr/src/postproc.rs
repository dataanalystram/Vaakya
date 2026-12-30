//! Caption post-processing that every backend's output goes through:
//! canonical nukta form, invisible-character clean-up, and pause-based
//! sentence punctuation (IndicConformer emits no punctuation at all).

use vaakya_core::Word;

/// Precomposed nukta letters (Unicode composition exclusions) → base + nukta,
/// i.e. the form NFC produces. ASR and lexicons then compare equal whichever
/// form the model's vocabulary used.
fn decompose_nukta(c: char) -> Option<[char; 2]> {
    let n_deva = '\u{093C}';
    let n_beng = '\u{09BC}';
    let n_guru = '\u{0A3C}';
    let n_orya = '\u{0B3C}';
    Some(match c {
        '\u{0958}' => ['\u{0915}', n_deva],
        '\u{0959}' => ['\u{0916}', n_deva],
        '\u{095A}' => ['\u{0917}', n_deva],
        '\u{095B}' => ['\u{091C}', n_deva],
        '\u{095C}' => ['\u{0921}', n_deva],
        '\u{095D}' => ['\u{0922}', n_deva],
        '\u{095E}' => ['\u{092B}', n_deva],
        '\u{095F}' => ['\u{092F}', n_deva],
        '\u{09DC}' => ['\u{09A1}', n_beng],
        '\u{09DD}' => ['\u{09A2}', n_beng],
        '\u{09DF}' => ['\u{09AF}', n_beng],
        '\u{0A33}' => ['\u{0A32}', n_guru],
        '\u{0A36}' => ['\u{0A38}', n_guru],
        '\u{0A59}' => ['\u{0A16}', n_guru],
        '\u{0A5A}' => ['\u{0A17}', n_guru],
        '\u{0A5B}' => ['\u{0A1C}', n_guru],
        '\u{0A5E}' => ['\u{0A2B}', n_guru],
        '\u{0B5C}' => ['\u{0B21}', n_orya],
        '\u{0B5D}' => ['\u{0B22}', n_orya],
        _ => return None,
    })
}

/// Canonical native-script text: nukta letters decomposed, zero-width space,
/// BOM and soft hyphen removed (ZWJ/ZWNJ are kept: they change rendering).
pub fn normalise_native(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{200B}' | '\u{FEFF}' | '\u{00AD}' => {}
            c => match decompose_nukta(c) {
                Some([a, b]) => {
                    out.push(a);
                    out.push(b);
                }
                None => out.push(c),
            },
        }
    }
    out
}

/// Sentence-final mark used for `lang` (ISO 639-1).
pub fn full_stop(lang: &str) -> &'static str {
    match lang {
        "hi" | "mr" | "ne" | "sa" | "bn" | "as" | "pa" | "or" | "mai" | "doi" | "kok" | "brx" => {
            "।"
        }
        "ur" | "sd" | "ks" => "۔",
        _ => ".",
    }
}

fn ends_sentence(w: &str) -> bool {
    w.ends_with(['.', '?', '!', '।', '॥', '۔', '؟'])
}

/// Adds a sentence-final mark to the word before every pause of at least
/// `min_pause_s` and to the last word, unless it already ends a sentence.
/// `roman` selects "." and capitalises each sentence's first letter.
pub fn punctuate(words: &mut [Word], lang: &str, min_pause_s: f64, roman: bool) {
    let stop = if roman { "." } else { full_stop(lang) };
    let n = words.len();
    let mut cap_next = roman;
    for i in 0..n {
        if cap_next {
            let w = &mut words[i].text;
            let mut cs = w.chars();
            if let Some(f) = cs.next() {
                *w = f.to_uppercase().chain(cs).collect();
            }
        }
        let pause_after = if i + 1 < n {
            words[i + 1].start - words[i].end >= min_pause_s
        } else {
            true
        };
        let w = &mut words[i].text;
        if pause_after && !w.is_empty() && !ends_sentence(w) {
            w.push_str(stop);
        }
        cap_next = roman && ends_sentence(&words[i].text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(t: &str, s: f64, e: f64) -> Word {
        Word {
            text: t.into(),
            start: s,
            end: e,
            prob: 1.0,
        }
    }

    #[test]
    fn nukta_and_invisibles_are_canonical() {
        assert_eq!(normalise_native("\u{095B}रा"), "\u{091C}\u{093C}रा");
        assert_eq!(normalise_native("क\u{200B}ल\u{FEFF}"), "कल");
        assert_eq!(normalise_native("ক্\u{200D}ষ"), "ক্\u{200D}ষ");
    }

    #[test]
    fn pauses_become_sentence_ends() {
        let mut v = vec![
            w("नमस्ते", 0.0, 0.5),
            w("दोस्तों", 0.6, 1.0),
            w("आज", 2.0, 2.2),
            w("हम", 2.3, 2.5),
        ];
        punctuate(&mut v, "hi", 0.7, false);
        let t: Vec<&str> = v.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(t, ["नमस्ते", "दोस्तों।", "आज", "हम।"]);
        let mut r = vec![
            w("namaste", 0.0, 0.5),
            w("doston", 1.5, 2.0),
            w("aaj?", 2.1, 2.2),
        ];
        punctuate(&mut r, "hi", 0.7, true);
        let t: Vec<&str> = r.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(t, ["Namaste.", "Doston", "aaj?"]);
        let mut u = vec![w("سلام", 0.0, 0.4)];
        punctuate(&mut u, "ur", 0.7, false);
        assert_eq!(u[0].text, "سلام۔");
    }
}
