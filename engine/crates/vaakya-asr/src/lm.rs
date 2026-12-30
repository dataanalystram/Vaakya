//! Tiny word n-gram language model (pure Rust, no KenLM) for CTC beam search.
//!
//! Interpolated absolute discounting (D = 0.75) up to trigram, interpolated
//! with an add-one unigram; unknown words get a fixed log-probability. Built in
//! memory from a plain-text corpus (one sentence per line), so there is no
//! binary format to maintain. Intended for small per-language corpora
//! (thousands to a few hundred thousand sentences).

use std::collections::HashMap;

const D: f64 = 0.75;
const BOS: &str = "<s>";
const EOS: &str = "</s>";

#[derive(Debug, Default)]
pub struct NgramLm {
    order: usize,
    uni: HashMap<String, u32>,
    total: u64,
    /// context (1 or 2 words joined by ' ') → (count, distinct followers, follower counts)
    ctx: HashMap<String, Ctx>,
    /// natural-log probability given to an out-of-vocabulary word
    pub oov_logp: f64,
}

#[derive(Debug, Default)]
struct Ctx {
    count: u32,
    next: HashMap<String, u32>,
}

/// Lower-cases and strips punctuation the way captions are scored; keeps
/// letters, combining marks and digits of every script.
pub fn normalise_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_alphanumeric() || is_mark(c) {
            out.extend(c.to_lowercase());
        } else if c == '\'' {
            // drop apostrophes inside words
        } else {
            out.push(' ');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Unicode combining marks used by Indic scripts (matras, virama, nukta,
/// anusvara …). `char::is_alphanumeric` is false for most of them.
pub fn is_mark(c: char) -> bool {
    let u = c as u32;
    // Indic blocks: Devanagari..Malayalam (0900–0D7F), Sinhala excluded
    if (0x0900..=0x0D7F).contains(&u) {
        let off = u & 0x7F;
        return (0x00..=0x03).contains(&off)
            || (0x3A..=0x4F).contains(&off)
            || (0x51..=0x57).contains(&off)
            || (0x62..=0x63).contains(&off);
    }
    // Arabic (Urdu/Sindhi) harakat
    (0x064B..=0x065F).contains(&u) || u == 0x0670 || (0x0300..=0x036F).contains(&u)
}

impl NgramLm {
    /// Builds a model of `order` (1–3) from corpus lines.
    pub fn from_lines<'a>(lines: impl IntoIterator<Item = &'a str>, order: usize) -> Self {
        let order = order.clamp(1, 3);
        let mut lm = NgramLm {
            order,
            oov_logp: (1e-7f64).ln(),
            ..Default::default()
        };
        for line in lines {
            let n = normalise_text(line);
            if n.is_empty() {
                continue;
            }
            let mut toks: Vec<&str> = vec![BOS; order - 1];
            toks.extend(n.split(' '));
            toks.push(EOS);
            for (i, w) in toks.iter().enumerate().skip(order - 1) {
                *lm.uni.entry((*w).to_string()).or_default() += 1;
                lm.total += 1;
                for k in 1..order {
                    if i >= k {
                        let c = toks[i - k..i].join(" ");
                        let e = lm.ctx.entry(c).or_default();
                        e.count += 1;
                        *e.next.entry((*w).to_string()).or_default() += 1;
                    }
                }
            }
        }
        lm
    }

    pub fn vocab_size(&self) -> usize {
        self.uni.len()
    }

    pub fn contains(&self, w: &str) -> bool {
        self.uni.contains_key(w)
    }

    fn p_uni(&self, w: &str) -> f64 {
        let v = self.uni.len() as f64 + 1.0;
        (self.uni.get(w).copied().unwrap_or(0) as f64 + 1.0) / (self.total as f64 + v)
    }

    fn p(&self, w: &str, hist: &[&str]) -> f64 {
        if hist.is_empty() {
            return self.p_uni(w);
        }
        let lower = self.p(w, &hist[1..]);
        match self.ctx.get(&hist.join(" ")) {
            Some(c) if c.count > 0 => {
                let cw = c.next.get(w).copied().unwrap_or(0) as f64;
                let n = c.count as f64;
                let lambda = D * c.next.len() as f64 / n;
                (cw - D).max(0.0) / n + lambda * lower
            }
            _ => lower,
        }
    }

    /// ln P(word | previous words). `prev` is the full history, most recent
    /// last; only the last `order − 1` words are used. Sentence start is
    /// implied when `prev` is shorter than the context.
    pub fn logp(&self, word: &str, prev: &[String]) -> f64 {
        let w = if word == EOS {
            EOS
        } else if self.uni.contains_key(word) {
            word
        } else {
            return self.oov_logp;
        };
        let k = self.order - 1;
        let mut hist: Vec<&str> = vec![];
        for i in 0..k {
            let back = k - i; // how many words back
            hist.push(if prev.len() >= back {
                prev[prev.len() - back].as_str()
            } else {
                BOS
            });
        }
        self.p(w, &hist).ln()
    }

    /// ln P(end of sentence | previous words).
    pub fn logp_end(&self, prev: &[String]) -> f64 {
        self.logp(EOS, prev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seen_continuations_beat_unseen() {
        let lm = NgramLm::from_lines(
            ["आज हम एक नया वीडियो बना रहे हैं", "हम एक नया गाना गा रहे हैं"],
            3,
        );
        let h: Vec<String> = ["हम", "एक"].iter().map(|s| s.to_string()).collect();
        assert!(lm.logp("नया", &h) > lm.logp("वीडियो", &h));
        assert!(lm.logp("वीडियो", &h) > lm.logp("xyz", &h));
        assert_eq!(lm.logp("xyz", &h), lm.oov_logp);
        // probabilities over the vocabulary (+ </s>) sum to ~1 for a seen context
        let mut s: f64 = lm.uni.keys().map(|w| lm.logp(w, &h).exp()).sum();
        if !lm.uni.contains_key(EOS) {
            s += lm.logp_end(&h).exp();
        }
        assert!((s - 1.0).abs() < 0.05, "sum {s}");
    }

    #[test]
    fn normalisation_keeps_indic_marks_and_drops_punctuation() {
        assert_eq!(normalise_text("नमस्ते, दोस्तों!"), "नमस्ते दोस्तों");
        assert_eq!(normalise_text("Hello  World."), "hello world");
        assert_eq!(normalise_text("வணக்கம்."), "வணக்கம்");
    }
}
