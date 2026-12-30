//! Caption segmentation: word list -> timed cues with balanced line breaks.
//!
//! Constraints (all configurable): max characters per line, max lines,
//! max reading speed (characters per second), min/max cue duration, break
//! on long pauses and sentence ends, and no orphan (lone trailing) word.

use crate::types::Word;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SegmentParams {
    pub max_chars_per_line: usize,
    pub max_lines: usize,
    /// Max reading speed in characters per second (Netflix-style ~17).
    pub max_cps: f64,
    pub min_duration: f64,
    pub max_duration: f64,
    /// A pause at least this long always starts a new cue.
    pub pause_break: f64,
    /// Gap kept between consecutive cues.
    pub min_gap: f64,
    /// Optional cap on words per cue (short-form "1–3 words" captions).
    pub max_words: Option<usize>,
}

impl Default for SegmentParams {
    fn default() -> Self {
        Self {
            max_chars_per_line: 42,
            max_lines: 2,
            max_cps: 17.0,
            min_duration: 0.8,
            max_duration: 6.0,
            pause_break: 0.6,
            min_gap: 0.04,
            max_words: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub lines: Vec<String>,
    /// Indices into the input word list: `[first, last]` inclusive.
    pub first_word: usize,
    pub last_word: usize,
}

impl Cue {
    pub fn text(&self) -> String {
        self.lines.join(" ")
    }
    pub fn chars(&self) -> usize {
        self.text().chars().count()
    }
    pub fn cps(&self) -> f64 {
        self.chars() as f64 / (self.end - self.start).max(1e-6)
    }
}

fn ends_sentence(w: &str) -> bool {
    matches!(
        w.chars().last(),
        Some('.') | Some('?') | Some('!') | Some('।') | Some('۔') | Some('؟')
    )
}

fn joined_len(words: &[Word]) -> usize {
    let n: usize = words.iter().map(|w| w.text.chars().count()).sum();
    n + words.len().saturating_sub(1)
}

/// Group words into cues.
pub fn segment(words: &[Word], p: &SegmentParams) -> Vec<Cue> {
    let words: Vec<Word> = words
        .iter()
        .filter(|w| !w.text.trim().is_empty())
        .cloned()
        .map(|mut w| {
            w.text = w.text.trim().to_string();
            w
        })
        .collect();
    if words.is_empty() {
        return vec![];
    }
    let cap = p.max_chars_per_line * p.max_lines;
    // groups of word indices; `hard[i]` = group i ended at a natural break
    let mut groups: Vec<(usize, usize)> = vec![];
    let mut hard: Vec<bool> = vec![];
    let mut s = 0;
    for i in 1..=words.len() {
        if i == words.len() {
            groups.push((s, i - 1));
            hard.push(true);
            break;
        }
        let cur = &words[s..i];
        let next = &words[i];
        let pause = next.start - words[i - 1].end;
        let would_len = joined_len(cur) + 1 + next.text.chars().count();
        let would_dur = next.end - words[s].start;
        let natural = pause >= p.pause_break || ends_sentence(&words[i - 1].text);
        let too_long = would_len > cap
            || would_dur > p.max_duration
            || p.max_words.is_some_and(|m| cur.len() >= m);
        if natural || too_long {
            groups.push((s, i - 1));
            hard.push(natural);
            s = i;
        }
    }
    // anti-orphan: a single-word cue after a length-forced split borrows a word
    for g in 1..groups.len() {
        let (a, b) = groups[g];
        let (pa, pb) = groups[g - 1];
        let single_words_cap = p.max_words.is_some_and(|m| m <= 1);
        if a == b && !hard[g - 1] && pb > pa && !single_words_cap {
            groups[g - 1] = (pa, pb - 1);
            groups[g] = (a - 1, b);
        }
    }

    let mut cues: Vec<Cue> = groups
        .iter()
        .map(|&(a, b)| Cue {
            start: words[a].start,
            end: words[b].end,
            lines: break_lines(&words[a..=b], p.max_chars_per_line, p.max_lines),
            first_word: a,
            last_word: b,
        })
        .collect();

    // timing: min duration and reading speed, without overlapping the next cue
    for i in 0..cues.len() {
        let limit = cues
            .get(i + 1)
            .map(|n| n.start - p.min_gap)
            .unwrap_or(f64::INFINITY);
        let c = &mut cues[i];
        let need_cps = c.chars() as f64 / p.max_cps;
        let want = need_cps.max(p.min_duration);
        if c.end - c.start < want {
            c.end = (c.start + want).min(limit).max(c.end);
        }
        if c.end > limit {
            c.end = limit.max(c.start + 0.01);
        }
    }
    cues
}

/// Split words into at most `max_lines` lines, balancing lengths and
/// avoiding a one-word last line when another split fits.
pub fn break_lines(words: &[Word], max_chars: usize, max_lines: usize) -> Vec<String> {
    let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    let full = texts.join(" ");
    if full.chars().count() <= max_chars || max_lines <= 1 || texts.len() < 2 {
        return vec![full];
    }
    // two-line balanced split (max_lines >= 2); longer content is rare
    // because segmentation caps cue length at max_chars * max_lines.
    let mut best: Option<(usize, f64)> = None;
    for k in 1..texts.len() {
        let l1 = texts[..k].join(" ").chars().count();
        let l2 = texts[k..].join(" ").chars().count();
        let over = l1.saturating_sub(max_chars) + l2.saturating_sub(max_chars);
        let mut cost = (l1 as f64 - l2 as f64).abs() + over as f64 * 100.0;
        if texts.len() - k == 1 || k == 1 {
            cost += 15.0; // orphan penalty
        }
        if ends_sentence(texts[k - 1]) || texts[k - 1].ends_with(',') {
            cost -= 8.0; // prefer punctuation breaks
        }
        if l2 > l1 {
            cost += 1.0; // slight preference for pyramid-down
        }
        if best.is_none_or(|(_, c)| cost < c) {
            best = Some((k, cost));
        }
    }
    let k = best.map(|b| b.0).unwrap_or(texts.len() / 2);
    let mut lines = vec![texts[..k].join(" ")];
    let rest = &words[k..];
    if max_lines > 2 && joined_len(rest) > max_chars {
        lines.extend(break_lines(rest, max_chars, max_lines - 1));
    } else {
        lines.push(texts[k..].join(" "));
    }
    lines
}

/// Map caption display text through a function (e.g. romanization) while
/// keeping timings: returns new words with transformed text.
pub fn map_text(words: &[Word], f: impl Fn(&str) -> String) -> Vec<Word> {
    words
        .iter()
        .map(|w| Word {
            text: f(&w.text),
            ..w.clone()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(spec: &[(&str, f64, f64)]) -> Vec<Word> {
        spec.iter().map(|(t, s, e)| Word::new(t, *s, *e)).collect()
    }

    fn even(text: &str, start: f64, step: f64) -> Vec<Word> {
        text.split_whitespace()
            .enumerate()
            .map(|(i, t)| {
                Word::new(
                    t,
                    start + i as f64 * step,
                    start + i as f64 * step + step * 0.9,
                )
            })
            .collect()
    }

    #[test]
    fn respects_line_and_char_limits() {
        let w = even(
            "this is a fairly long sentence that should definitely be split into more than one caption because it keeps going on and on",
            0.0,
            0.3,
        );
        let p = SegmentParams::default();
        let cues = segment(&w, &p);
        assert!(cues.len() >= 2);
        for c in &cues {
            assert!(c.lines.len() <= 2, "{c:?}");
            for l in &c.lines {
                assert!(l.chars().count() <= 42, "line too long: {l}");
            }
        }
        // every word appears exactly once, in order
        let total: usize = cues.iter().map(|c| c.last_word - c.first_word + 1).sum();
        assert_eq!(total, w.len());
    }

    #[test]
    fn breaks_on_pause_and_sentence_end() {
        let w = ws(&[
            ("Hello", 0.0, 0.4),
            ("there.", 0.45, 0.9),
            ("New", 1.0, 1.2),
            ("idea", 1.25, 1.6),
            ("after", 3.0, 3.3),
            ("pause", 3.35, 3.7),
        ]);
        let cues = segment(&w, &SegmentParams::default());
        let texts: Vec<String> = cues.iter().map(|c| c.text()).collect();
        assert_eq!(texts, vec!["Hello there.", "New idea", "after pause"]);
    }

    #[test]
    fn no_orphan_last_cue() {
        // 9 words of 9 chars: cap 2*20=40 chars -> 4 words per cue, leaving 1
        let p = SegmentParams {
            max_chars_per_line: 20,
            ..Default::default()
        };
        let w = even("aaaaaaaaa bbbbbbbbb ccccccccc ddddddddd eeeeeeeee fffffffff ggggggggg hhhhhhhhh iiiiiiiii", 0.0, 0.3);
        let cues = segment(&w, &p);
        assert!(cues.iter().all(|c| c.last_word > c.first_word), "{cues:?}");
    }

    #[test]
    fn min_duration_and_cps_without_overlap() {
        let w = ws(&[("Wow", 0.0, 0.1), ("next", 0.5, 0.6), ("thing", 0.62, 0.7)]);
        let p = SegmentParams {
            pause_break: 0.3,
            ..Default::default()
        };
        let cues = segment(&w, &p);
        assert_eq!(cues.len(), 2);
        assert!(cues[0].end <= cues[1].start - p.min_gap + 1e-9);
        assert!(cues[0].end > 0.1);
        assert!(cues[1].end - cues[1].start >= p.min_duration - 1e-9);
    }

    #[test]
    fn max_words_mode() {
        let w = even("one two three four five six seven", 0.0, 0.3);
        let p = SegmentParams {
            max_words: Some(3),
            ..Default::default()
        };
        let cues = segment(&w, &p);
        assert!(cues.iter().all(|c| c.last_word - c.first_word < 3));
    }

    #[test]
    fn line_break_prefers_balance() {
        let w = even(
            "the quick brown fox jumps over the lazy dog again",
            0.0,
            0.2,
        );
        let lines = break_lines(&w, 32, 2);
        assert_eq!(lines.len(), 2);
        let (a, b) = (lines[0].len() as i32, lines[1].len() as i32);
        assert!((a - b).abs() <= 10, "{lines:?}");
    }

    #[test]
    fn empty_input() {
        assert!(segment(&[], &SegmentParams::default()).is_empty());
    }
}
