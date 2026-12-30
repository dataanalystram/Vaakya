//! CTC helpers (pure Rust, no model needed): log-softmax, greedy decoding,
//! Viterbi forced alignment of any token sequence (used to word-time RNNT
//! output), and SentencePiece-piece → word grouping with timings.

use vaakya_core::Word;

/// Row-major `[frames][vocab]` log-probabilities.
pub struct LogProbs {
    pub data: Vec<f32>,
    pub frames: usize,
    pub vocab: usize,
}

impl LogProbs {
    /// Builds from raw logits and applies log-softmax per frame.
    pub fn from_logits(mut data: Vec<f32>, frames: usize, vocab: usize) -> Self {
        for t in 0..frames {
            log_softmax(&mut data[t * vocab..(t + 1) * vocab]);
        }
        Self {
            data,
            frames,
            vocab,
        }
    }
    #[inline]
    pub fn at(&self, t: usize, k: usize) -> f32 {
        self.data[t * self.vocab + k]
    }
    pub fn row(&self, t: usize) -> &[f32] {
        &self.data[t * self.vocab..(t + 1) * self.vocab]
    }
}

pub fn log_softmax(row: &mut [f32]) {
    let m = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let s: f32 = row.iter().map(|v| (v - m).exp()).sum();
    let l = m + s.ln();
    for v in row.iter_mut() {
        *v -= l;
    }
}

/// One emitted token with its frame span `[start, end)` and probability.
#[derive(Debug, Clone, PartialEq)]
pub struct TokenSpan {
    pub id: usize,
    pub start: usize,
    pub end: usize,
    pub prob: f32,
}

/// Greedy CTC: argmax per frame, collapse repeats, drop blanks.
pub fn greedy(lp: &LogProbs, blank: usize) -> Vec<TokenSpan> {
    let mut out: Vec<TokenSpan> = vec![];
    let mut prev = usize::MAX;
    for t in 0..lp.frames {
        let row = lp.row(t);
        let (k, v) = row
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(k, v)| (k, *v))
            .unwrap_or((blank, 0.0));
        if k != blank {
            if k == prev {
                if let Some(last) = out.last_mut() {
                    last.end = t + 1;
                    last.prob = last.prob.max(v.exp());
                }
            } else {
                out.push(TokenSpan {
                    id: k,
                    start: t,
                    end: t + 1,
                    prob: v.exp(),
                });
            }
        }
        prev = k;
    }
    out
}

/// Viterbi CTC forced alignment of `tokens` against `lp`. Returns one span per
/// token (frames where that token is emitted), or None if the sequence cannot
/// fit (more frames needed than available).
pub fn force_align(lp: &LogProbs, tokens: &[usize], blank: usize) -> Option<Vec<TokenSpan>> {
    let t_len = lp.frames;
    if tokens.is_empty() {
        return Some(vec![]);
    }
    // extended label sequence: b t1 b t2 b ... tn b
    let mut ext = Vec::with_capacity(tokens.len() * 2 + 1);
    ext.push(blank);
    for &k in tokens {
        ext.push(k);
        ext.push(blank);
    }
    let s_len = ext.len();
    let neg = f32::NEG_INFINITY;
    let mut dp = vec![neg; t_len * s_len];
    let mut bp = vec![0u8; t_len * s_len]; // 0: stay, 1: from s-1, 2: from s-2
    if t_len == 0 {
        return None;
    }
    dp[0] = lp.at(0, ext[0]);
    if s_len > 1 {
        dp[1] = lp.at(0, ext[1]);
    }
    for t in 1..t_len {
        for s in 0..s_len {
            let mut best = dp[(t - 1) * s_len + s];
            let mut how = 0u8;
            if s >= 1 && dp[(t - 1) * s_len + s - 1] > best {
                best = dp[(t - 1) * s_len + s - 1];
                how = 1;
            }
            if s >= 2
                && ext[s] != blank
                && ext[s] != ext[s - 2]
                && dp[(t - 1) * s_len + s - 2] > best
            {
                best = dp[(t - 1) * s_len + s - 2];
                how = 2;
            }
            if best > neg {
                dp[t * s_len + s] = best + lp.at(t, ext[s]);
                bp[t * s_len + s] = how;
            }
        }
    }
    let last = (t_len - 1) * s_len;
    let mut s = if s_len >= 2 && dp[last + s_len - 2] > dp[last + s_len - 1] {
        s_len - 2
    } else {
        s_len - 1
    };
    if dp[last + s] == neg {
        return None;
    }
    let mut state_at = vec![0usize; t_len];
    for t in (0..t_len).rev() {
        state_at[t] = s;
        if t > 0 {
            s -= bp[t * s_len + s] as usize;
        }
    }
    let mut spans: Vec<TokenSpan> = tokens
        .iter()
        .map(|&id| TokenSpan {
            id,
            start: usize::MAX,
            end: 0,
            prob: 0.0,
        })
        .collect();
    for (t, &st) in state_at.iter().enumerate() {
        if st % 2 == 1 {
            let i = st / 2;
            let sp = &mut spans[i];
            sp.start = sp.start.min(t);
            sp.end = sp.end.max(t + 1);
            sp.prob = sp.prob.max(lp.at(t, ext[st]).exp());
        }
    }
    if spans.iter().any(|s| s.start == usize::MAX) {
        return None;
    }
    Some(spans)
}

/// Settings for [`beam_search`].
#[derive(Debug, Clone, Copy)]
pub struct BeamOptions {
    pub beam: usize,
    /// Only the `top_k` most likely non-blank tokens per frame are expanded.
    pub top_k: usize,
    /// LM weight (natural-log units) and per-word insertion bonus.
    pub alpha: f32,
    pub beta: f32,
}

impl Default for BeamOptions {
    fn default() -> Self {
        Self {
            beam: 16,
            top_k: 8,
            // chosen on FLEURS dev (reports/data/asr_ctc_lm_fleurs_dev*.json): the
            // FLEURS-train trigram helps by <0.1 pt WER at best, so the LM is
            // off by default; these are the weights to use when one is loaded.
            alpha: 0.1,
            beta: 0.5,
        }
    }
}

#[derive(Clone)]
struct Beam {
    /// ln P(prefix, ends in blank) / (ends in last token), acoustic only
    pb: f32,
    pnb: f32,
    /// accumulated alpha·lnP_lm + beta per completed word
    lm: f32,
    /// completed words and the word being spelled
    words: Vec<String>,
    partial: String,
}

fn lse(a: f32, b: f32) -> f32 {
    if a == f32::NEG_INFINITY {
        return b;
    }
    if b == f32::NEG_INFINITY {
        return a;
    }
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

/// CTC prefix beam search over SentencePiece pieces (`▁` starts a word) with an
/// optional word n-gram LM applied when each word completes (shallow fusion).
/// Returns the best token-id sequence; time it with [`force_align`].
pub fn beam_search(
    lp: &LogProbs,
    blank: usize,
    vocab: &[String],
    lm: Option<&crate::lm::NgramLm>,
    o: &BeamOptions,
) -> Vec<usize> {
    use std::collections::HashMap;
    let neg = f32::NEG_INFINITY;
    let starts_word = |k: usize| vocab.get(k).is_some_and(|p| p.starts_with('\u{2581}'));
    let body = |k: usize| {
        vocab
            .get(k)
            .map(|p| p.replace('\u{2581}', ""))
            .unwrap_or_default()
    };
    let word_score = |words: &[String], w: &str| -> f32 {
        match lm {
            Some(m) if !w.is_empty() => {
                o.alpha * m.logp(&crate::lm::normalise_text(w), words) as f32 + o.beta
            }
            _ => 0.0,
        }
    };
    let mut beams: HashMap<Vec<usize>, Beam> = HashMap::new();
    beams.insert(
        vec![],
        Beam {
            pb: 0.0,
            pnb: neg,
            lm: 0.0,
            words: vec![],
            partial: String::new(),
        },
    );
    for t in 0..lp.frames {
        let row = lp.row(t);
        let mut cand: Vec<usize> = (0..row.len()).filter(|&k| k != blank).collect();
        cand.sort_by(|&a, &b| row[b].total_cmp(&row[a]));
        cand.truncate(o.top_k);
        let mut next: HashMap<Vec<usize>, Beam> = HashMap::new();
        for (prefix, b) in &beams {
            let tot = lse(b.pb, b.pnb);
            // blank: prefix unchanged
            let e = next.entry(prefix.clone()).or_insert_with(|| Beam {
                pb: neg,
                pnb: neg,
                ..b.clone()
            });
            e.pb = lse(e.pb, tot + row[blank]);
            // repeat of the last token without a blank: prefix unchanged
            if let Some(&last) = prefix.last() {
                e.pnb = lse(e.pnb, b.pnb + row[last]);
            }
            for &k in &cand {
                let p = row[k];
                let mut np = prefix.clone();
                np.push(k);
                // same token again needs a blank in between
                let from = if prefix.last() == Some(&k) { b.pb } else { tot };
                if from == neg {
                    continue;
                }
                let e = next.entry(np).or_insert_with(|| {
                    let mut nb = Beam {
                        pb: neg,
                        pnb: neg,
                        ..b.clone()
                    };
                    if starts_word(k) && !nb.partial.is_empty() {
                        let w = std::mem::take(&mut nb.partial);
                        nb.lm += word_score(&nb.words, &w);
                        nb.words.push(crate::lm::normalise_text(&w));
                    }
                    nb.partial.push_str(&body(k));
                    nb
                });
                e.pnb = lse(e.pnb, from + p);
            }
        }
        let mut v: Vec<(Vec<usize>, Beam)> = next.into_iter().collect();
        v.sort_by(|a, b| {
            let sa = lse(a.1.pb, a.1.pnb) + a.1.lm;
            let sb = lse(b.1.pb, b.1.pnb) + b.1.lm;
            sb.total_cmp(&sa)
        });
        v.truncate(o.beam.max(1));
        beams = v.into_iter().collect();
    }
    // finish the last word (+ end of sentence) before the final ranking
    beams
        .into_iter()
        .map(|(p, b)| {
            let mut s = lse(b.pb, b.pnb) + b.lm;
            if let Some(m) = lm {
                let mut words = b.words.clone();
                if !b.partial.is_empty() {
                    s += word_score(&words, &b.partial);
                    words.push(crate::lm::normalise_text(&b.partial));
                }
                s += o.alpha * m.logp_end(&words) as f32;
            }
            (p, s)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
        .unwrap_or_default()
}

/// Groups SentencePiece pieces (`▁` marks a word start) into timed words.
/// `frame_sec` is seconds per encoder frame; `offset` is added to all times.
pub fn spans_to_words(
    spans: &[TokenSpan],
    vocab: &[String],
    frame_sec: f64,
    offset: f64,
) -> Vec<Word> {
    let mut words: Vec<Word> = vec![];
    let mut cur: Option<(String, usize, usize, Vec<f32>)> = None;
    let flush = |c: Option<(String, usize, usize, Vec<f32>)>, words: &mut Vec<Word>| {
        if let Some((text, s, e, probs)) = c {
            let text = text.trim().to_string();
            if !text.is_empty() {
                words.push(Word {
                    text,
                    start: offset + s as f64 * frame_sec,
                    end: offset + e as f64 * frame_sec,
                    prob: probs.iter().sum::<f32>() / probs.len().max(1) as f32,
                });
            }
        }
    };
    for sp in spans {
        let piece = vocab.get(sp.id).map(String::as_str).unwrap_or("");
        if piece == "<unk>" {
            continue;
        }
        let starts_word = piece.starts_with('\u{2581}');
        let body = piece.replace('\u{2581}', "");
        if starts_word || cur.is_none() {
            flush(cur.take(), &mut words);
            cur = Some((body, sp.start, sp.end, vec![sp.prob]));
        } else if let Some((t, _, e, p)) = cur.as_mut() {
            t.push_str(&body);
            *e = sp.end;
            p.push(sp.prob);
        }
    }
    flush(cur, &mut words);
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lp_from(rows: &[&[f32]]) -> LogProbs {
        let v = rows[0].len();
        let data: Vec<f32> = rows.iter().flat_map(|r| r.iter().map(|p| p.ln())).collect();
        LogProbs {
            data,
            frames: rows.len(),
            vocab: v,
        }
    }

    #[test]
    fn greedy_collapses_and_drops_blank() {
        // vocab: 0=a 1=b 2=blank
        let lp = lp_from(&[
            &[0.8, 0.1, 0.1],
            &[0.8, 0.1, 0.1],
            &[0.1, 0.1, 0.8],
            &[0.8, 0.1, 0.1],
            &[0.1, 0.8, 0.1],
        ]);
        let g = greedy(&lp, 2);
        let ids: Vec<usize> = g.iter().map(|s| s.id).collect();
        assert_eq!(ids, vec![0, 0, 1]);
        assert_eq!((g[0].start, g[0].end), (0, 2));
        assert_eq!((g[2].start, g[2].end), (4, 5));
    }

    #[test]
    fn force_align_places_tokens_in_order() {
        let lp = lp_from(&[
            &[0.1, 0.1, 0.8],
            &[0.7, 0.2, 0.1],
            &[0.1, 0.1, 0.8],
            &[0.2, 0.7, 0.1],
            &[0.2, 0.7, 0.1],
            &[0.1, 0.1, 0.8],
        ]);
        let a = force_align(&lp, &[0, 1], 2).unwrap();
        assert_eq!((a[0].start, a[0].end), (1, 2));
        assert_eq!((a[1].start, a[1].end), (3, 5));
        // repeated token needs a blank between → still fits in 6 frames
        let r = force_align(&lp, &[1, 1], 2).unwrap();
        assert!(r[0].end <= r[1].start);
        // too many tokens for the frames
        assert!(force_align(&lp, &[0, 1, 0, 1, 0, 1, 0], 2).is_none());
    }

    #[test]
    fn pieces_group_into_timed_words() {
        let vocab: Vec<String> = ["<unk>", "▁नम", "स्ते", "▁दो", "स्तों"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let spans = vec![
            TokenSpan {
                id: 1,
                start: 1,
                end: 2,
                prob: 0.9,
            },
            TokenSpan {
                id: 2,
                start: 3,
                end: 4,
                prob: 0.7,
            },
            TokenSpan {
                id: 3,
                start: 6,
                end: 7,
                prob: 1.0,
            },
            TokenSpan {
                id: 4,
                start: 8,
                end: 9,
                prob: 1.0,
            },
        ];
        let w = spans_to_words(&spans, &vocab, 0.08, 1.0);
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].text, "नमस्ते");
        assert!((w[0].start - 1.08).abs() < 1e-9 && (w[0].end - 1.32).abs() < 1e-9);
        assert!((w[0].prob - 0.8).abs() < 1e-6);
        assert_eq!(w[1].text, "दोस्तों");
    }

    #[test]
    fn beam_without_lm_matches_greedy_on_peaked_input() {
        let lp = lp_from(&[
            &[0.8, 0.1, 0.1],
            &[0.8, 0.1, 0.1],
            &[0.1, 0.1, 0.8],
            &[0.8, 0.1, 0.1],
            &[0.1, 0.8, 0.1],
        ]);
        let vocab: Vec<String> = ["▁a", "b", "<b>"].iter().map(|s| s.to_string()).collect();
        let g: Vec<usize> = greedy(&lp, 2).iter().map(|s| s.id).collect();
        assert_eq!(
            beam_search(&lp, 2, &vocab, None, &BeamOptions::default()),
            g
        );
    }

    #[test]
    fn beam_sums_paths_that_greedy_misses() {
        // best single path is "blank blank" (0.36) but P("a") = 1 − 0.36 > 0.5
        let lp = lp_from(&[&[0.4, 0.6], &[0.4, 0.6]]);
        let vocab: Vec<String> = ["▁a", "<b>"].iter().map(|s| s.to_string()).collect();
        assert!(greedy(&lp, 1).is_empty());
        assert_eq!(
            beam_search(&lp, 1, &vocab, None, &BeamOptions::default()),
            vec![0]
        );
    }

    #[test]
    fn lm_breaks_an_acoustic_tie_towards_the_known_word() {
        // vocab: 0=▁ghar 1=▁gar 2=blank; acoustics slightly prefer "gar"
        let vocab: Vec<String> = ["▁ghar", "▁gar", "<b>"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let lp = lp_from(&[&[0.45, 0.5, 0.05], &[0.05, 0.05, 0.9]]);
        let lm = crate::lm::NgramLm::from_lines(["ghar", "mera ghar", "ghar aao"], 2);
        let o = BeamOptions {
            alpha: 1.0,
            beta: 0.0,
            ..Default::default()
        };
        assert_eq!(beam_search(&lp, 2, &vocab, None, &o), vec![1]);
        assert_eq!(beam_search(&lp, 2, &vocab, Some(&lm), &o), vec![0]);
    }

    #[test]
    fn log_softmax_normalises() {
        let mut r = vec![1.0, 2.0, 3.0];
        log_softmax(&mut r);
        let s: f32 = r.iter().map(|v| v.exp()).sum();
        assert!((s - 1.0).abs() < 1e-5);
    }
}
