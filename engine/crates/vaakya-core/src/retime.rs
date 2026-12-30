//! Instant re-time after caption text edits.
//!
//! Given the words of a caption (or one line of it) and the text the user typed, produce new words
//! whose untouched members keep their exact times and whose new members get sensible times inside
//! the original span. Pure, deterministic, offline. The TypeScript port in
//! `web/src/app/(app)/_ui/retime.ts` must agree exactly; both run `engine/testdata/retime_cases.json`.
//! Plan: `docs/plans/retime-2026-12-30.md`.

use crate::types::Word;

/// Shortest time a new word is given when the span allows it (seconds).
pub const MIN_WORD: f64 = 0.12;

/// One output word, with the index of the old word it was kept verbatim from (if any).
#[derive(Debug, Clone, PartialEq)]
pub struct Retimed {
    pub word: Word,
    pub kept: Option<usize>,
}

/// Whitespace set used for tokenising (Rust's `char::is_whitespace`, spelled out so the TS port
/// splits identically).
pub fn is_space(c: char) -> bool {
    matches!(c as u32,
        0x09..=0x0D | 0x20 | 0x85 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000)
}

/// Split typed text into word tokens.
pub fn tokenize(text: &str) -> Vec<String> {
    text.split(is_space)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .collect()
}

/// Unicode general category M* (Mn, Mc, Me) ranges, Unicode 15.0, generated with Python
/// `unicodedata`. Same table as the TS port.
#[rustfmt::skip]
const MARKS: &[(u32, u32)] = &[
    (0x0300, 0x036F), (0x0483, 0x0489), (0x0591, 0x05BD), (0x05BF, 0x05BF), (0x05C1, 0x05C2), (0x05C4, 0x05C5),
    (0x05C7, 0x05C7), (0x0610, 0x061A), (0x064B, 0x065F), (0x0670, 0x0670), (0x06D6, 0x06DC), (0x06DF, 0x06E4),
    (0x06E7, 0x06E8), (0x06EA, 0x06ED), (0x0711, 0x0711), (0x0730, 0x074A), (0x07A6, 0x07B0), (0x07EB, 0x07F3),
    (0x07FD, 0x07FD), (0x0816, 0x0819), (0x081B, 0x0823), (0x0825, 0x0827), (0x0829, 0x082D), (0x0859, 0x085B),
    (0x0898, 0x089F), (0x08CA, 0x08E1), (0x08E3, 0x0903), (0x093A, 0x093C), (0x093E, 0x094F), (0x0951, 0x0957),
    (0x0962, 0x0963), (0x0981, 0x0983), (0x09BC, 0x09BC), (0x09BE, 0x09C4), (0x09C7, 0x09C8), (0x09CB, 0x09CD),
    (0x09D7, 0x09D7), (0x09E2, 0x09E3), (0x09FE, 0x09FE), (0x0A01, 0x0A03), (0x0A3C, 0x0A3C), (0x0A3E, 0x0A42),
    (0x0A47, 0x0A48), (0x0A4B, 0x0A4D), (0x0A51, 0x0A51), (0x0A70, 0x0A71), (0x0A75, 0x0A75), (0x0A81, 0x0A83),
    (0x0ABC, 0x0ABC), (0x0ABE, 0x0AC5), (0x0AC7, 0x0AC9), (0x0ACB, 0x0ACD), (0x0AE2, 0x0AE3), (0x0AFA, 0x0AFF),
    (0x0B01, 0x0B03), (0x0B3C, 0x0B3C), (0x0B3E, 0x0B44), (0x0B47, 0x0B48), (0x0B4B, 0x0B4D), (0x0B55, 0x0B57),
    (0x0B62, 0x0B63), (0x0B82, 0x0B82), (0x0BBE, 0x0BC2), (0x0BC6, 0x0BC8), (0x0BCA, 0x0BCD), (0x0BD7, 0x0BD7),
    (0x0C00, 0x0C04), (0x0C3C, 0x0C3C), (0x0C3E, 0x0C44), (0x0C46, 0x0C48), (0x0C4A, 0x0C4D), (0x0C55, 0x0C56),
    (0x0C62, 0x0C63), (0x0C81, 0x0C83), (0x0CBC, 0x0CBC), (0x0CBE, 0x0CC4), (0x0CC6, 0x0CC8), (0x0CCA, 0x0CCD),
    (0x0CD5, 0x0CD6), (0x0CE2, 0x0CE3), (0x0CF3, 0x0CF3), (0x0D00, 0x0D03), (0x0D3B, 0x0D3C), (0x0D3E, 0x0D44),
    (0x0D46, 0x0D48), (0x0D4A, 0x0D4D), (0x0D57, 0x0D57), (0x0D62, 0x0D63), (0x0D81, 0x0D83), (0x0DCA, 0x0DCA),
    (0x0DCF, 0x0DD4), (0x0DD6, 0x0DD6), (0x0DD8, 0x0DDF), (0x0DF2, 0x0DF3), (0x0E31, 0x0E31), (0x0E34, 0x0E3A),
    (0x0E47, 0x0E4E), (0x0EB1, 0x0EB1), (0x0EB4, 0x0EBC), (0x0EC8, 0x0ECE), (0x0F18, 0x0F19), (0x0F35, 0x0F35),
    (0x0F37, 0x0F37), (0x0F39, 0x0F39), (0x0F3E, 0x0F3F), (0x0F71, 0x0F84), (0x0F86, 0x0F87), (0x0F8D, 0x0F97),
    (0x0F99, 0x0FBC), (0x0FC6, 0x0FC6), (0x102B, 0x103E), (0x1056, 0x1059), (0x105E, 0x1060), (0x1062, 0x1064),
    (0x1067, 0x106D), (0x1071, 0x1074), (0x1082, 0x108D), (0x108F, 0x108F), (0x109A, 0x109D), (0x135D, 0x135F),
    (0x1712, 0x1715), (0x1732, 0x1734), (0x1752, 0x1753), (0x1772, 0x1773), (0x17B4, 0x17D3), (0x17DD, 0x17DD),
    (0x180B, 0x180D), (0x180F, 0x180F), (0x1885, 0x1886), (0x18A9, 0x18A9), (0x1920, 0x192B), (0x1930, 0x193B),
    (0x1A17, 0x1A1B), (0x1A55, 0x1A5E), (0x1A60, 0x1A7C), (0x1A7F, 0x1A7F), (0x1AB0, 0x1ACE), (0x1B00, 0x1B04),
    (0x1B34, 0x1B44), (0x1B6B, 0x1B73), (0x1B80, 0x1B82), (0x1BA1, 0x1BAD), (0x1BE6, 0x1BF3), (0x1C24, 0x1C37),
    (0x1CD0, 0x1CD2), (0x1CD4, 0x1CE8), (0x1CED, 0x1CED), (0x1CF4, 0x1CF4), (0x1CF7, 0x1CF9), (0x1DC0, 0x1DFF),
    (0x20D0, 0x20F0), (0x2CEF, 0x2CF1), (0x2D7F, 0x2D7F), (0x2DE0, 0x2DFF), (0x302A, 0x302F), (0x3099, 0x309A),
    (0xA66F, 0xA672), (0xA674, 0xA67D), (0xA69E, 0xA69F), (0xA6F0, 0xA6F1), (0xA802, 0xA802), (0xA806, 0xA806),
    (0xA80B, 0xA80B), (0xA823, 0xA827), (0xA82C, 0xA82C), (0xA880, 0xA881), (0xA8B4, 0xA8C5), (0xA8E0, 0xA8F1),
    (0xA8FF, 0xA8FF), (0xA926, 0xA92D), (0xA947, 0xA953), (0xA980, 0xA983), (0xA9B3, 0xA9C0), (0xA9E5, 0xA9E5),
    (0xAA29, 0xAA36), (0xAA43, 0xAA43), (0xAA4C, 0xAA4D), (0xAA7B, 0xAA7D), (0xAAB0, 0xAAB0), (0xAAB2, 0xAAB4),
    (0xAAB7, 0xAAB8), (0xAABE, 0xAABF), (0xAAC1, 0xAAC1), (0xAAEB, 0xAAEF), (0xAAF5, 0xAAF6), (0xABE3, 0xABEA),
    (0xABEC, 0xABED), (0xFB1E, 0xFB1E), (0xFE00, 0xFE0F), (0xFE20, 0xFE2F), (0x101FD, 0x101FD), (0x102E0, 0x102E0),
    (0x10376, 0x1037A), (0x10A01, 0x10A03), (0x10A05, 0x10A06), (0x10A0C, 0x10A0F), (0x10A38, 0x10A3A), (0x10A3F, 0x10A3F),
    (0x10AE5, 0x10AE6), (0x10D24, 0x10D27), (0x10EAB, 0x10EAC), (0x10EFD, 0x10EFF), (0x10F46, 0x10F50), (0x10F82, 0x10F85),
    (0x11000, 0x11002), (0x11038, 0x11046), (0x11070, 0x11070), (0x11073, 0x11074), (0x1107F, 0x11082), (0x110B0, 0x110BA),
    (0x110C2, 0x110C2), (0x11100, 0x11102), (0x11127, 0x11134), (0x11145, 0x11146), (0x11173, 0x11173), (0x11180, 0x11182),
    (0x111B3, 0x111C0), (0x111C9, 0x111CC), (0x111CE, 0x111CF), (0x1122C, 0x11237), (0x1123E, 0x1123E), (0x11241, 0x11241),
    (0x112DF, 0x112EA), (0x11300, 0x11303), (0x1133B, 0x1133C), (0x1133E, 0x11344), (0x11347, 0x11348), (0x1134B, 0x1134D),
    (0x11357, 0x11357), (0x11362, 0x11363), (0x11366, 0x1136C), (0x11370, 0x11374), (0x11435, 0x11446), (0x1145E, 0x1145E),
    (0x114B0, 0x114C3), (0x115AF, 0x115B5), (0x115B8, 0x115C0), (0x115DC, 0x115DD), (0x11630, 0x11640), (0x116AB, 0x116B7),
    (0x1171D, 0x1172B), (0x1182C, 0x1183A), (0x11930, 0x11935), (0x11937, 0x11938), (0x1193B, 0x1193E), (0x11940, 0x11940),
    (0x11942, 0x11943), (0x119D1, 0x119D7), (0x119DA, 0x119E0), (0x119E4, 0x119E4), (0x11A01, 0x11A0A), (0x11A33, 0x11A39),
    (0x11A3B, 0x11A3E), (0x11A47, 0x11A47), (0x11A51, 0x11A5B), (0x11A8A, 0x11A99), (0x11C2F, 0x11C36), (0x11C38, 0x11C3F),
    (0x11C92, 0x11CA7), (0x11CA9, 0x11CB6), (0x11D31, 0x11D36), (0x11D3A, 0x11D3A), (0x11D3C, 0x11D3D), (0x11D3F, 0x11D45),
    (0x11D47, 0x11D47), (0x11D8A, 0x11D8E), (0x11D90, 0x11D91), (0x11D93, 0x11D97), (0x11EF3, 0x11EF6), (0x11F00, 0x11F01),
    (0x11F03, 0x11F03), (0x11F34, 0x11F3A), (0x11F3E, 0x11F42), (0x13440, 0x13440), (0x13447, 0x13455), (0x16AF0, 0x16AF4),
    (0x16B30, 0x16B36), (0x16F4F, 0x16F4F), (0x16F51, 0x16F87), (0x16F8F, 0x16F92), (0x16FE4, 0x16FE4), (0x16FF0, 0x16FF1),
    (0x1BC9D, 0x1BC9E), (0x1CF00, 0x1CF2D), (0x1CF30, 0x1CF46), (0x1D165, 0x1D169), (0x1D16D, 0x1D172), (0x1D17B, 0x1D182),
    (0x1D185, 0x1D18B), (0x1D1AA, 0x1D1AD), (0x1D242, 0x1D244), (0x1DA00, 0x1DA36), (0x1DA3B, 0x1DA6C), (0x1DA75, 0x1DA75),
    (0x1DA84, 0x1DA84), (0x1DA9B, 0x1DA9F), (0x1DAA1, 0x1DAAF), (0x1E000, 0x1E006), (0x1E008, 0x1E018), (0x1E01B, 0x1E021),
    (0x1E023, 0x1E024), (0x1E026, 0x1E02A), (0x1E08F, 0x1E08F), (0x1E130, 0x1E136), (0x1E2AE, 0x1E2AE), (0x1E2EC, 0x1E2EF),
    (0x1E4EC, 0x1E4EF), (0x1E8D0, 0x1E8D6), (0x1E944, 0x1E94A), (0xE0100, 0xE01EF),
];

fn is_mark(c: char) -> bool {
    let c = c as u32;
    MARKS
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                std::cmp::Ordering::Less
            } else if lo > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// Visible weight of a token: Unicode scalars that are not combining marks (matras, viramas,
/// nuktas…) and not ZWJ/ZWNJ. At least 1, so every word gets a share.
pub fn weight(token: &str) -> usize {
    token
        .chars()
        .filter(|&c| c != '\u{200C}' && c != '\u{200D}' && !is_mark(c))
        .count()
        .max(1)
}

/// Deterministic LCS alignment: for each token, the old index it matches (if any).
fn align(old: &[Word], toks: &[String]) -> Vec<Option<usize>> {
    let (n, m) = (old.len(), toks.len());
    let w = m + 1;
    let mut dp = vec![0u32; (n + 1) * (m + 1)];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i * w + j] = if old[i].text == toks[j] {
                dp[(i + 1) * w + j + 1] + 1
            } else {
                dp[(i + 1) * w + j].max(dp[i * w + j + 1])
            };
        }
    }
    let mut out = vec![None; m];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old[i].text == toks[j] && dp[i * w + j] == dp[(i + 1) * w + j + 1] + 1 {
            out[j] = Some(i);
            i += 1;
            j += 1;
        } else if dp[(i + 1) * w + j] >= dp[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

fn round_ms(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Re-time like [`retime`], also reporting which old word each output word was kept from.
pub fn retime_detailed(old: &[Word], new_text: &str) -> Vec<Retimed> {
    let toks = tokenize(new_text);
    if toks.is_empty() {
        return Vec::new();
    }
    if old.is_empty() {
        return toks
            .iter()
            .enumerate()
            .map(|(k, t)| Retimed {
                word: Word::new(
                    t,
                    round_ms(k as f64 * MIN_WORD),
                    round_ms((k + 1) as f64 * MIN_WORD),
                ),
                kept: None,
            })
            .collect();
    }
    let span_lo = old[0].start;
    let span_hi = old[old.len() - 1].end.max(span_lo);
    let matched = align(old, &toks);
    let mut anchor = matched.clone();
    let m = toks.len();

    // Demote anchors until every unanchored run fits n·MIN_WORD.
    'outer: loop {
        let mut j = 0;
        while j < m {
            if anchor[j].is_some() {
                j += 1;
                continue;
            }
            let a = j;
            while j < m && anchor[j].is_none() {
                j += 1;
            }
            let b = j; // run is a..b
            let lo = if a > 0 {
                old[anchor[a - 1].unwrap()].end
            } else {
                span_lo
            };
            let hi = if b < m {
                old[anchor[b].unwrap()].start
            } else {
                span_hi
            };
            if hi - lo < (b - a) as f64 * MIN_WORD {
                if a > 0 {
                    anchor[a - 1] = None;
                    continue 'outer;
                } else if b < m {
                    anchor[b] = None;
                    continue 'outer;
                }
            }
        }
        break;
    }

    let mut out: Vec<Retimed> = Vec::with_capacity(m);
    let mut j = 0;
    while j < m {
        if let Some(i) = anchor[j] {
            out.push(Retimed {
                word: old[i].clone(),
                kept: Some(i),
            });
            j += 1;
            continue;
        }
        let a = j;
        while j < m && anchor[j].is_none() {
            j += 1;
        }
        let b = j;
        let lo = if a > 0 {
            old[anchor[a - 1].unwrap()].end
        } else {
            span_lo
        };
        let hi = if b < m {
            old[anchor[b].unwrap()].start
        } else {
            span_hi
        };
        let hi = hi.max(lo);
        let n = b - a;
        let d = hi - lo;
        let ws: Vec<f64> = toks[a..b].iter().map(|t| weight(t) as f64).collect();
        let total: f64 = ws.iter().sum();
        let fits = d >= n as f64 * MIN_WORD;
        let extra = d - n as f64 * MIN_WORD;
        let mut acc = lo;
        let mut prev = lo;
        for (k, tok) in toks[a..b].iter().enumerate() {
            acc += if fits {
                MIN_WORD + extra * ws[k] / total
            } else {
                d / n as f64
            };
            let end = if k + 1 == n {
                hi
            } else {
                round_ms(acc).clamp(lo, hi)
            };
            // Re-attach the source word's other fields when this token demoted an anchor.
            let mut w = match matched[a + k] {
                Some(i) => old[i].clone(),
                None => Word::new(tok, prev, end),
            };
            w.start = prev;
            w.end = end;
            out.push(Retimed {
                word: w,
                kept: None,
            });
            prev = end;
        }
    }
    out
}

/// Re-time `old` (sorted words) to the text the user typed. Unchanged words keep their exact
/// times; new and replaced words share the span between their anchored neighbours, weighted by
/// visible characters; deletions drop.
pub fn retime(old: &[Word], new_text: &str) -> Vec<Word> {
    retime_detailed(old, new_text)
        .into_iter()
        .map(|r| r.word)
        .collect()
}

/// Re-time one caption line `words[start..end]` inside the full word list. Words outside the
/// range are returned untouched.
pub fn retime_range(words: &[Word], start: usize, end: usize, new_text: &str) -> Vec<Word> {
    let end = end.min(words.len());
    let start = start.min(end);
    let mut out = words[..start].to_vec();
    out.extend(retime(&words[start..end], new_text));
    out.extend_from_slice(&words[end..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn ws(v: &[(&str, f64, f64)]) -> Vec<Word> {
        v.iter().map(|&(t, s, e)| Word::new(t, s, e)).collect()
    }
    fn texts(v: &[Word]) -> Vec<&str> {
        v.iter().map(|w| w.text.as_str()).collect()
    }
    fn check_invariants(old: &[Word], text: &str, out: &[Retimed]) {
        let toks = tokenize(text);
        assert_eq!(
            out.iter().map(|r| r.word.text.clone()).collect::<Vec<_>>(),
            toks
        );
        if old.is_empty() || out.is_empty() {
            return;
        }
        let (lo, hi) = (old[0].start, old[old.len() - 1].end);
        for (k, r) in out.iter().enumerate() {
            let w = &r.word;
            assert!(w.start <= w.end, "start>end at {k}: {w:?}");
            assert!(
                w.start >= lo && w.end <= hi,
                "outside span at {k}: {w:?} [{lo},{hi}]"
            );
            if k > 0 {
                assert!(
                    out[k - 1].word.end <= w.start,
                    "overlap at {k}: {:?} {:?}",
                    out[k - 1].word,
                    w
                );
            }
            if let Some(i) = r.kept {
                assert_eq!(w, &old[i], "kept word changed");
            }
        }
        let kept: Vec<usize> = out.iter().filter_map(|r| r.kept).collect();
        assert!(kept.windows(2).all(|p| p[0] < p[1]), "kept out of order");
        if hi - lo >= toks.len() as f64 * MIN_WORD {
            for r in out.iter().filter(|r| r.kept.is_none()) {
                assert!(
                    r.word.duration() >= MIN_WORD - 0.0011,
                    "too short: {:?}",
                    r.word
                );
            }
        }
    }

    fn line() -> Vec<Word> {
        ws(&[
            ("the", 0.0, 0.2),
            ("quick", 0.2, 0.6),
            ("brown", 0.7, 1.0),
            ("fox", 1.0, 1.4),
        ])
    }

    #[test]
    fn unchanged_text_is_identity() {
        let old = line();
        assert_eq!(retime(&old, "the quick brown fox"), old);
        assert_eq!(retime(&old, "  the\tquick\n brown  fox "), old);
    }

    #[test]
    fn replace_one_word_takes_its_gap() {
        let old = line();
        let out = retime(&old, "the slow brown fox");
        assert_eq!(texts(&out), ["the", "slow", "brown", "fox"]);
        assert_eq!(out[0], old[0]);
        assert_eq!((out[1].start, out[1].end), (0.2, 0.7));
        assert_eq!(out[2], old[2]);
        assert_eq!(out[3], old[3]);
    }

    #[test]
    fn split_one_word_shares_its_span() {
        let old = ws(&[("ab", 0.0, 0.5), ("cd", 0.5, 1.0)]);
        let out = retime_detailed(&old, "ab xy cd");
        check_invariants(&old, "ab xy cd", &out);
        // No room between ab and cd: "ab" is demoted and shares its 0.5 s with "xy".
        assert_eq!(out[0].kept, None);
        assert_eq!((out[0].word.start, out[0].word.end), (0.0, 0.25));
        assert_eq!((out[1].word.start, out[1].word.end), (0.25, 0.5));
        assert_eq!(out[2].kept, Some(1));
        // Typing two words into one chip that matches neither: both share the chip span.
        let out = retime(&old, "a b cd");
        assert_eq!(texts(&out), ["a", "b", "cd"]);
        assert_eq!(
            (out[0].start, out[0].end, out[1].start, out[1].end),
            (0.0, 0.25, 0.25, 0.5)
        );
    }

    #[test]
    fn merge_two_words_into_one() {
        let old = line();
        let out = retime(&old, "the quickbrown fox");
        assert_eq!(texts(&out), ["the", "quickbrown", "fox"]);
        assert_eq!((out[1].start, out[1].end), (0.2, 1.0));
    }

    #[test]
    fn deletion_drops_and_keeps_others() {
        let old = line();
        let out = retime(&old, "the brown fox");
        assert_eq!(out, vec![old[0].clone(), old[2].clone(), old[3].clone()]);
    }

    #[test]
    fn edits_at_start_and_end() {
        let old = line();
        let out = retime_detailed(&old, "so the quick brown fox");
        check_invariants(&old, "so the quick brown fox", &out);
        assert_eq!(out[0].word.start, 0.0);
        let out = retime_detailed(&old, "the quick brown fox jumps");
        check_invariants(&old, "the quick brown fox jumps", &out);
        assert_eq!(out.last().unwrap().word.end, 1.4);
        let out = retime_detailed(&old, "a quick brown dog");
        check_invariants(&old, "a quick brown dog", &out);
        assert_eq!((out[0].word.start, out[0].word.end), (0.0, 0.2));
        assert_eq!((out[3].word.start, out[3].word.end), (1.0, 1.4));
    }

    #[test]
    fn all_new_text_spreads_by_weight() {
        let old = line();
        let out = retime_detailed(&old, "aaaa b");
        check_invariants(&old, "aaaa b", &out);
        // span 1.4, min 0.24, extra 1.16 split 4:1 → 0.12+0.928 = 1.048
        assert_eq!(out[0].word.end, 1.048);
        assert_eq!(out[1].word.end, 1.4);
    }

    #[test]
    fn empty_text_and_empty_old() {
        assert!(retime(&line(), "").is_empty());
        assert!(retime(&line(), "  \n ").is_empty());
        let out = retime(&[], "x y");
        assert_eq!((out[1].start, out[1].end), (0.12, 0.24));
    }

    #[test]
    fn indic_weights_ignore_marks_viramas_and_joiners() {
        // Telugu: క్ష (ka + virama + ssa) is 2 visible; నమస్కారం = న మ స ్ క ా ర ం → 5 base + marks.
        assert_eq!(weight("క్ష"), 2);
        assert_eq!(weight("నమస్కారం"), 5);
        // Hindi: नमस्ते = न म स ् त े → 4; क्‍ष with ZWJ → 2.
        assert_eq!(weight("नमस्ते"), 4);
        assert_eq!(weight("क्\u{200D}ष"), 2);
        assert_eq!(weight("hello"), 5);
        assert_eq!(weight("\u{094D}"), 1);
    }

    #[test]
    fn telugu_and_hindi_edits() {
        let te = ws(&[
            ("నేను", 0.0, 0.4),
            ("ఇంటికి", 0.4, 0.9),
            ("వెళ్తున్నాను", 0.9, 1.8),
        ]);
        let t = "నేను రేపు ఇంటికి వెళ్తాను";
        let out = retime_detailed(&te, t);
        check_invariants(&te, t, &out);
        assert_eq!(out[0].kept, None); // demoted: no gap before ఇంటికి
        assert_eq!(out[2].kept, Some(1));
        assert_eq!((out[3].word.start, out[3].word.end), (0.9, 1.8));

        let hi = ws(&[
            ("मैं", 1.0, 1.3),
            ("घर", 1.5, 1.8),
            ("जा", 1.8, 2.0),
            ("रहा", 2.0, 2.3),
            ("हूँ", 2.3, 2.6),
        ]);
        let t = "मैं कल घर जा रहा था";
        let out = retime_detailed(&hi, t);
        check_invariants(&hi, t, &out);
        assert_eq!(out[0].kept, Some(0));
        assert_eq!((out[1].word.start, out[1].word.end), (1.3, 1.5)); // fills the pause
        assert_eq!((out[5].word.start, out[5].word.end), (2.3, 2.6));
    }

    #[test]
    fn range_variant_touches_only_the_line() {
        let mut all = line();
        all.extend(ws(&[("jumps", 2.0, 2.4), ("over", 2.4, 2.7)]));
        let out = retime_range(&all, 0, 4, "the quick red fox");
        assert_eq!(out.len(), 6);
        assert_eq!(&out[4..], &all[4..]);
        assert_eq!((out[2].start, out[2].end), (0.6, 1.0));
        let out = retime_range(&all, 4, 6, "");
        assert_eq!(out, all[..4].to_vec());
    }

    #[test]
    fn demoted_anchor_keeps_prob() {
        let mut old = ws(&[("ab", 0.0, 0.5), ("cd", 0.5, 1.0)]);
        old[0].prob = 0.4;
        let out = retime(&old, "ab ef cd");
        assert_eq!(out[0].prob, 0.4);
        assert_eq!(out[1].prob, 1.0);
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n as u64) as usize
        }
    }

    #[test]
    fn property_random_edits() {
        let vocab = [
            "నేను",
            "ఇంటికి",
            "వెళ్తాను",
            "క్ష",
            "मैं",
            "घर",
            "जा",
            "नमस्ते",
            "क्\u{200D}ष",
            "the",
            "fox",
            "a",
            "ok",
            "ഫോൺ",
            "x",
        ];
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for case in 0..3000 {
            let n = 1 + rng.below(9);
            let mut t = rng.below(5000) as f64 / 1000.0;
            let mut old = Vec::new();
            for _ in 0..n {
                t += [0.0, 0.0, 0.05, 0.3, 0.8][rng.below(5)];
                let d = [0.0, 0.03, 0.12, 0.25, 0.6][rng.below(5)];
                old.push(Word::new(
                    vocab[rng.below(vocab.len())],
                    round_ms(t),
                    round_ms(t + d),
                ));
                t = round_ms(t + d);
            }
            let mut toks: Vec<String> = old.iter().map(|w| w.text.clone()).collect();
            for _ in 0..1 + rng.below(4) {
                let pos = rng.below(toks.len() + 1);
                let v = vocab[rng.below(vocab.len())].to_string();
                match rng.below(5) {
                    0 if pos < toks.len() => {
                        toks.remove(pos);
                    }
                    1 if pos < toks.len() => toks[pos] = v,
                    2 if pos < toks.len() => {
                        let w = toks[pos].clone();
                        toks.splice(pos..=pos, [w, v]);
                    }
                    _ => toks.insert(pos, v),
                }
            }
            if case % 97 == 0 {
                toks.clear();
            }
            let text = toks.join(if case % 2 == 0 { " " } else { "  \t" });
            let out = retime_detailed(&old, &text);
            check_invariants(&old, &text, &out);
            // Unedited text keeps every word.
            let same: String = old
                .iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(retime(&old, &same), old, "identity failed on case {case}");
        }
    }

    // ---------------- shared fixture (also run by web/tests/unit/retime.spec.ts)
    const FIXTURE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/retime_cases.json"
    );

    fn words_of(v: &Value) -> Vec<Word> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|w| {
                Word::new(
                    w["text"].as_str().unwrap(),
                    w["start"].as_f64().unwrap(),
                    w["end"].as_f64().unwrap(),
                )
            })
            .collect()
    }
    fn run_case(c: &Value) -> Vec<Word> {
        let old = words_of(&c["old"]);
        let text = c["text"].as_str().unwrap();
        match c.get("range").and_then(Value::as_array) {
            Some(r) => retime_range(
                &old,
                r[0].as_u64().unwrap() as usize,
                r[1].as_u64().unwrap() as usize,
                text,
            ),
            None => retime(&old, text),
        }
    }
    fn to_json(v: &[Word]) -> Value {
        Value::Array(
            v.iter()
                .map(|w| serde_json::json!({"text": w.text, "start": round_ms(w.start), "end": round_ms(w.end)}))
                .collect(),
        )
    }

    #[test]
    fn shared_fixture_matches() {
        let f: Value = serde_json::from_str(&std::fs::read_to_string(FIXTURE).unwrap()).unwrap();
        assert_eq!(f["min_word"].as_f64().unwrap(), MIN_WORD);
        let cases = f["cases"].as_array().unwrap();
        assert!(cases.len() >= 20, "fixture too small");
        for c in cases {
            let got = to_json(&run_case(c));
            assert_eq!(got, c["expected"], "fixture case {}", c["name"]);
        }
    }

    /// `cargo test -p vaakya-core regen_retime_fixture -- --ignored` rewrites the expected outputs.
    #[test]
    #[ignore]
    fn regen_retime_fixture() {
        let mut f: Value =
            serde_json::from_str(&std::fs::read_to_string(FIXTURE).unwrap()).unwrap();
        for c in f["cases"].as_array_mut().unwrap() {
            let got = to_json(&run_case(c));
            c["expected"] = got;
        }
        std::fs::write(FIXTURE, serde_json::to_string_pretty(&f).unwrap() + "\n").unwrap();
    }
}
