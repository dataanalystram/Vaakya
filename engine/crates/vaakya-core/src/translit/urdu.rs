//! Urdu (Perso-Arabic) -> Roman Urdu. Urdu writes few short vowels, so this
//! is heuristic: long-vowel letters (ا و ی ے) are read as vowels between
//! consonants, an "a" is inserted between bare consonants, and a lexicon
//! covers the most frequent function words. Expect lower accuracy than the
//! Brahmic path; ISO mode emits a letter-by-letter consonantal skeleton.

use super::lexicon;
use super::{Lang, RomanOptions, RomanStyle};

#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    Cons(&'static str),
    Alif,
    Waw,
    Yeh,
    BariYe,
    HehGoal,
    DoChashmi,
    NoonGhunna,
    Ain,
    Skip,
    Harakat(&'static str),
}

fn class(c: char) -> Option<K> {
    Some(match c {
        'ا' | 'أ' => K::Alif,
        'آ' => K::Cons("aa"),
        'ب' => K::Cons("b"),
        'پ' => K::Cons("p"),
        'ت' | 'ط' | 'ٹ' => K::Cons("t"),
        'ث' | 'س' | 'ص' => K::Cons("s"),
        'ج' => K::Cons("j"),
        'چ' => K::Cons("ch"),
        'ح' => K::Cons("h"),
        'خ' => K::Cons("kh"),
        'د' | 'ڈ' => K::Cons("d"),
        'ذ' | 'ز' | 'ض' | 'ظ' => K::Cons("z"),
        'ر' | 'ڑ' => K::Cons("r"),
        'ژ' => K::Cons("zh"),
        'ش' => K::Cons("sh"),
        'ع' => K::Ain,
        'غ' => K::Cons("gh"),
        'ف' => K::Cons("f"),
        'ق' => K::Cons("q"),
        'ک' | 'ك' => K::Cons("k"),
        'گ' => K::Cons("g"),
        'ل' => K::Cons("l"),
        'م' => K::Cons("m"),
        'ن' => K::Cons("n"),
        'ں' => K::NoonGhunna,
        'و' | 'ؤ' => K::Waw,
        'ہ' | 'ه' | 'ة' => K::HehGoal,
        'ھ' => K::DoChashmi,
        // Sindhi additions
        'ڪ' => K::Cons("k"),
        'ڳ' | 'ڱ' => K::Cons("g"),
        'ڄ' => K::Cons("j"),
        'ٻ' | 'ڀ' => K::Cons("b"),
        'ڏ' | 'ڊ' | 'ڌ' | 'ڍ' => K::Cons("d"),
        'ڙ' => K::Cons("r"),
        'ٺ' | 'ٿ' => K::Cons("th"),
        'ٽ' => K::Cons("t"),
        'ڦ' => K::Cons("ph"),
        'ڇ' => K::Cons("chh"),
        'ڻ' => K::Cons("n"),
        'ڃ' => K::Cons("ny"),
        'ی' | 'ي' | 'ى' | 'ئ' => K::Yeh,
        'ے' | 'ۓ' => K::BariYe,
        'ء' | 'ٔ' | 'ّ' | 'ْ' => K::Skip,
        'َ' => K::Harakat("a"),
        'ِ' => K::Harakat("i"),
        'ُ' => K::Harakat("u"),
        _ => return None,
    })
}

pub(crate) fn romanize_word(run: &str, lang: Lang, opts: &RomanOptions) -> String {
    let mut out = String::new();
    for w in run.split_inclusive(|c: char| class(c).is_none()) {
        let (word, tail): (String, String) = w.chars().partition(|c| class(*c).is_some());
        if !word.is_empty() {
            if opts.style == RomanStyle::Colloquial && opts.lexicon {
                if let Some(hit) = lexicon::lookup(lang, &word) {
                    out.push_str(hit);
                    out.push_str(&tail);
                    continue;
                }
            }
            out.push_str(&word_rules(&word, opts.style));
        }
        out.push_str(&tail.replace('،', ",").replace('؟', "?").replace('۔', "."));
    }
    out
}

fn word_rules(word: &str, style: RomanStyle) -> String {
    let ks: Vec<K> = word.chars().filter_map(class).collect();
    let n = ks.len();
    let mut s = String::new();
    let mut prev_cons = false; // last emitted unit was a bare consonant
    for (i, k) in ks.iter().enumerate() {
        let first = i == 0;
        let last = i + 1 == n;
        let next_is_vowel_letter = matches!(
            ks.get(i + 1),
            Some(K::Alif) | Some(K::Waw) | Some(K::Yeh) | Some(K::BariYe) | Some(K::Harakat(_))
        );
        match *k {
            K::Cons(c) => {
                if prev_cons && style == RomanStyle::Colloquial {
                    s.push('a');
                }
                s.push_str(c);
                prev_cons = c != "aa";
            }
            K::DoChashmi => {
                s.push('h');
                prev_cons = true;
            }
            K::Alif => {
                if first {
                    s.push('a');
                } else if style == RomanStyle::Colloquial && i == 1 && !last {
                    s.push_str("aa");
                } else {
                    s.push('a');
                }
                prev_cons = false;
            }
            K::Waw => {
                if first || (next_is_vowel_letter && !last) {
                    s.push(if style == RomanStyle::Colloquial {
                        'w'
                    } else {
                        'v'
                    });
                    prev_cons = true;
                } else {
                    s.push_str(if last { "o" } else { "oo" });
                    prev_cons = false;
                }
            }
            K::Yeh => {
                if first || next_is_vowel_letter {
                    if prev_cons && style == RomanStyle::Colloquial && !first {
                        s.push('i');
                    }
                    s.push('y');
                    prev_cons = true;
                } else if last {
                    s.push('i');
                    prev_cons = false;
                } else {
                    s.push_str(if style == RomanStyle::Colloquial {
                        "e"
                    } else {
                        "ī"
                    });
                    prev_cons = false;
                }
            }
            K::BariYe => {
                s.push('e');
                prev_cons = false;
            }
            K::HehGoal => {
                if last && !first {
                    if prev_cons {
                        s.push('a');
                    }
                    prev_cons = false;
                } else {
                    if prev_cons && style == RomanStyle::Colloquial {
                        s.push('a');
                    }
                    s.push('h');
                    prev_cons = true;
                }
            }
            K::NoonGhunna => {
                s.push('n');
                prev_cons = false;
            }
            K::Ain => {
                if style == RomanStyle::Iso {
                    s.push('ʿ');
                } else if first {
                    s.push('a');
                }
            }
            K::Harakat(v) => {
                s.push_str(v);
                prev_cons = false;
            }
            K::Skip => {}
        }
    }
    s
}
