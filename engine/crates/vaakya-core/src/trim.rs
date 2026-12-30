//! Auto Trim: proposes reversible cuts for dead air, fillers, stutters and
//! repeated takes / false starts. Nothing is destructive: a [`TrimPlan`] is a
//! list of [`Cut`] records, each with a reason and an `active` flag that the
//! user can toggle (restore) before rendering.

use crate::translit::{self, Lang, RomanOptions, Script};
use crate::types::{Span, Word};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutReason {
    Silence,
    Filler,
    Stutter,
    RepeatedTake,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    pub id: u32,
    pub start: f64,
    pub end: f64,
    pub reason: CutReason,
    /// Indices of transcript words removed by this cut.
    pub words: Vec<usize>,
    /// Human-readable explanation shown in the review list.
    pub detail: String,
    pub confidence: f32,
    /// Applied when rendering. `false` = proposed but restored/not applied.
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TrimParams {
    /// Pauses longer than this are shortened.
    pub max_pause: f64,
    /// Silence kept on each side of a shortened pause.
    pub keep_pad: f64,
    pub fillers: bool,
    /// Also cut context-dependent fillers ("like", "matlab", "basically").
    pub aggressive_fillers: bool,
    pub stutters: bool,
    pub repeated_takes: bool,
    /// Token-sequence similarity needed to call two phrases the same take.
    pub repeat_similarity: f64,
    pub max_ngram: usize,
    pub min_cut: f64,
    /// VAD silences at least this long are cut even when ASR word timings
    /// overlap them (Whisper often stretches a word across a long pause).
    pub vad_only_min: f64,
}

impl Default for TrimParams {
    fn default() -> Self {
        Self {
            max_pause: 0.5,
            keep_pad: 0.12,
            fillers: true,
            aggressive_fillers: false,
            stutters: true,
            repeated_takes: true,
            repeat_similarity: 0.8,
            max_ngram: 8,
            min_cut: 0.08,
            vad_only_min: 1.0,
        }
    }
}

/// Always-filler tokens (normalized, Roman). Native-script fillers are
/// romanized first, so `अम्म`/`उम्म` match here too.
pub const HARD_FILLERS: &[&str] = &[
    "um", "umm", "ummm", "uh", "uhh", "uhm", "er", "erm", "ah", "ahh", "hmm", "hm", "mm", "mmm",
    "amm", "hamm", "aaa",
];

/// Context-dependent fillers (English + Indian languages, Roman forms).
pub const SOFT_FILLERS: &[&str] = &[
    "like",
    "basically",
    "actually",
    "literally",
    "you know",
    "i mean",
    "sort of",
    "kind of",
    "matlab",
    "yaani",
    "yani",
    "kya bolte",
    "kya kehte",
    "ante",
    "mane",
    "mhanje",
    "etle",
    "andre",
    "pinne",
    "apdi",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrimPlan {
    pub duration: f64,
    pub cuts: Vec<Cut>,
}

fn guess_lang(word: &str) -> Option<Lang> {
    match translit::detect_script(word) {
        Script::Deva => Some(Lang::Hi),
        Script::Beng => Some(Lang::Bn),
        Script::Guru => Some(Lang::Pa),
        Script::Gujr => Some(Lang::Gu),
        Script::Orya => Some(Lang::Or),
        Script::Taml => Some(Lang::Ta),
        Script::Telu => Some(Lang::Te),
        Script::Knda => Some(Lang::Kn),
        Script::Mlym => Some(Lang::Ml),
        Script::Arab => Some(Lang::Ur),
        _ => None,
    }
}

/// Normalize a word for matching: romanize Indic scripts, lowercase, strip
/// punctuation and trailing hyphens.
pub fn normalize(word: &str, lang: Option<Lang>) -> String {
    let l = lang.or_else(|| guess_lang(word));
    let roman = match l {
        Some(l) if translit::detect_script(word) != Script::Latn => {
            translit::romanize(word, l, &RomanOptions::default())
        }
        _ => word.to_string(),
    };
    roman
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '\'')
        .collect()
}

fn similarity(a: &[String], b: &[String]) -> f64 {
    // token-level Levenshtein ratio
    let (n, m) = (a.len(), b.len());
    if n == 0 && m == 0 {
        return 1.0;
    }
    let mut prev: Vec<usize> = (0..=m).collect();
    for i in 1..=n {
        let mut cur = vec![i; m + 1];
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    1.0 - prev[m] as f64 / n.max(m) as f64
}

/// Build a trim plan from word timings (and optional VAD silences).
pub fn plan(
    words: &[Word],
    duration: f64,
    vad_silences: Option<&[Span]>,
    lang: Option<Lang>,
    p: &TrimParams,
) -> TrimPlan {
    let norm: Vec<String> = words.iter().map(|w| normalize(&w.text, lang)).collect();
    let mut cuts: Vec<Cut> = vec![];
    let mut covered = vec![false; words.len()];

    // 1) repeated takes / false starts: phrase at i re-said at j, keep later take
    if p.repeated_takes && words.len() >= 4 {
        for n in (2..=p.max_ngram.min(words.len() / 2)).rev() {
            let mut i = 0;
            while i + n <= words.len() {
                if covered[i] || norm[i].is_empty() {
                    i += 1;
                    continue;
                }
                let window = (n + 4).max(3 * n);
                let mut found = None;
                for j in (i + n)..=(i + window).min(words.len().saturating_sub(n)) {
                    if covered[j..j + n].iter().any(|c| *c) {
                        continue;
                    }
                    if similarity(&norm[i..i + n], &norm[j..j + n]) >= p.repeat_similarity
                        && norm[i] == norm[j]
                    {
                        found = Some(j);
                        break;
                    }
                }
                if let Some(j) = found {
                    let idx: Vec<usize> = (i..j).collect();
                    for k in &idx {
                        covered[*k] = true;
                    }
                    cuts.push(Cut {
                        id: 0,
                        start: words[i].start,
                        end: words[j].start,
                        reason: CutReason::RepeatedTake,
                        detail: format!(
                            "\"{}\" said again — keeping the later take",
                            words[i..i + n]
                                .iter()
                                .map(|w| w.text.as_str())
                                .collect::<Vec<_>>()
                                .join(" ")
                        ),
                        words: idx,
                        confidence: (0.6 + 0.05 * n as f32).min(0.95),
                        active: true,
                    });
                    i = j;
                } else {
                    i += 1;
                }
            }
        }
    }

    // 2) stutters: repeated single word / partial word
    if p.stutters {
        for i in 0..words.len().saturating_sub(1) {
            if covered[i] || covered[i + 1] || norm[i].is_empty() {
                continue;
            }
            let (a, b) = (&norm[i], &norm[i + 1]);
            let gap = words[i + 1].start - words[i].end;
            let partial = words[i].text.trim_end().ends_with('-')
                || (a.chars().count() <= 3 && b.starts_with(a.as_str()) && b.len() > a.len());
            let same = a == b;
            if (same || partial) && gap < 1.0 {
                // identical longer words may be deliberate reduplication
                // ("dheere dheere", "very very"): propose, don't apply.
                let short = a.chars().count() <= 3;
                let active = partial || short || gap >= 0.25;
                covered[i] = true;
                cuts.push(Cut {
                    id: 0,
                    start: words[i].start,
                    end: words[i + 1].start,
                    reason: CutReason::Stutter,
                    words: vec![i],
                    detail: if partial {
                        format!("false start \"{}\"", words[i].text)
                    } else {
                        format!("repeated \"{}\"", words[i].text)
                    },
                    confidence: if active { 0.8 } else { 0.4 },
                    active,
                });
            }
        }
    }

    // 3) fillers
    if p.fillers {
        let mut i = 0;
        while i < words.len() {
            if covered[i] {
                i += 1;
                continue;
            }
            let two = if i + 1 < words.len() {
                format!("{} {}", norm[i], norm[i + 1])
            } else {
                String::new()
            };
            let (len, hard, soft) = if SOFT_FILLERS.contains(&two.as_str()) {
                (2, false, true)
            } else if HARD_FILLERS.contains(&norm[i].as_str()) {
                (1, true, false)
            } else if SOFT_FILLERS.contains(&norm[i].as_str()) {
                (1, false, true)
            } else {
                (0, false, false)
            };
            if len > 0 && !covered[i..i + len].iter().any(|c| *c) {
                let last = i + len - 1;
                let before = if i == 0 {
                    1.0
                } else {
                    words[i].start - words[i - 1].end
                };
                let after = words
                    .get(last + 1)
                    .map(|n| n.start - words[last].end)
                    .unwrap_or(1.0);
                let isolated = before >= 0.2 || after >= 0.2;
                let active = hard || (soft && (p.aggressive_fillers || isolated));
                if hard || soft {
                    let idx: Vec<usize> = (i..=last).collect();
                    for k in &idx {
                        covered[*k] = true;
                    }
                    let end = words
                        .get(last + 1)
                        .map(|n| n.start)
                        .unwrap_or(words[last].end);
                    cuts.push(Cut {
                        id: 0,
                        start: words[i].start,
                        end: end.min(words[last].end + 0.15).max(words[last].end),
                        reason: CutReason::Filler,
                        words: idx,
                        detail: format!(
                            "filler \"{}\"{}",
                            words[i..=last]
                                .iter()
                                .map(|w| w.text.as_str())
                                .collect::<Vec<_>>()
                                .join(" "),
                            if hard { "" } else { " (context word)" }
                        ),
                        confidence: if hard {
                            0.9
                        } else if active {
                            0.6
                        } else {
                            0.35
                        },
                        active,
                    });
                }
                i += len;
                continue;
            }
            i += 1;
        }
    }

    // 4) silences: word gaps (and lead/tail) longer than max_pause
    let mut gaps: Vec<Span> = vec![];
    let mut t = 0.0;
    for w in words {
        if w.start - t > p.max_pause {
            gaps.push(Span::new(t, w.start));
        }
        t = t.max(w.end);
    }
    if duration - t > p.max_pause {
        gaps.push(Span::new(t, duration));
    }
    if words.is_empty() {
        gaps.clear();
    }
    for g in gaps {
        let lead = g.start == 0.0;
        let tail = (g.end - duration).abs() < 1e-9;
        let mut s = if lead { 0.0 } else { g.start + p.keep_pad };
        let mut e = if tail { duration } else { g.end - p.keep_pad };
        if let Some(sil) = vad_silences {
            // only cut where VAD agrees there is no sound
            if let Some(best) = sil
                .iter()
                .map(|v| Span::new(v.start.max(s), v.end.min(e)))
                .filter(|v| v.len() > 0.0)
                .max_by(|a, b| a.len().total_cmp(&b.len()))
            {
                s = best.start;
                e = best.end;
            } else {
                continue;
            }
        }
        if e - s >= p.min_cut {
            cuts.push(Cut {
                id: 0,
                start: s,
                end: e,
                reason: CutReason::Silence,
                words: vec![],
                detail: format!("{:.1}s of silence", g.len()),
                confidence: 0.95,
                active: true,
            });
        }
    }

    // 5) long VAD silences that the word gaps missed because ASR timestamps
    //    smear a word over the pause (lower confidence; one click restores)
    if let (Some(sil), false) = (vad_silences, words.is_empty()) {
        for v in sil.iter().filter(|v| v.len() >= p.vad_only_min) {
            let lead = v.start <= 0.0;
            let tail = (v.end - duration).abs() < 1e-6 || v.end >= duration;
            let s = if lead { 0.0 } else { v.start + p.keep_pad };
            let e = if tail { duration } else { v.end - p.keep_pad };
            if e - s < p.min_cut {
                continue;
            }
            let span = Span::new(s, e);
            let already: f64 = cuts
                .iter()
                .map(|c| (c.end.min(e) - c.start.max(s)).max(0.0))
                .sum();
            if already >= 0.5 * span.len() {
                continue;
            }
            cuts.push(Cut {
                id: 0,
                start: s,
                end: e,
                reason: CutReason::Silence,
                words: vec![],
                detail: format!(
                    "{:.1}s of silence (audio level; word timings overlap it)",
                    v.len()
                ),
                confidence: 0.7,
                active: true,
            });
        }
    }

    cuts.sort_by(|a, b| a.start.total_cmp(&b.start));
    for (k, c) in cuts.iter_mut().enumerate() {
        c.id = k as u32 + 1;
    }
    TrimPlan { duration, cuts }
}

impl TrimPlan {
    /// Restore (deactivate) a cut. Returns false if the id is unknown.
    pub fn restore(&mut self, id: u32) -> bool {
        self.set_active(id, false)
    }

    /// Re-apply a cut.
    pub fn apply(&mut self, id: u32) -> bool {
        self.set_active(id, true)
    }

    pub fn set_active(&mut self, id: u32, active: bool) -> bool {
        match self.cuts.iter_mut().find(|c| c.id == id) {
            Some(c) => {
                c.active = active;
                true
            }
            None => false,
        }
    }

    /// Active cuts merged into non-overlapping spans.
    pub fn removed_spans(&self) -> Vec<Span> {
        let mut v: Vec<Span> = self
            .cuts
            .iter()
            .filter(|c| c.active && c.end > c.start)
            .map(|c| Span::new(c.start.max(0.0), c.end.min(self.duration)))
            .collect();
        v.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut out: Vec<Span> = vec![];
        for s in v {
            if let Some(l) = out.last_mut() {
                if s.start <= l.end {
                    l.end = l.end.max(s.end);
                    continue;
                }
            }
            out.push(s);
        }
        out
    }

    /// Spans of the source that survive, in order.
    pub fn keep_segments(&self) -> Vec<Span> {
        let mut keep = vec![];
        let mut t = 0.0;
        for r in self.removed_spans() {
            if r.start > t {
                keep.push(Span::new(t, r.start));
            }
            t = r.end;
        }
        if self.duration > t {
            keep.push(Span::new(t, self.duration));
        }
        keep
    }

    pub fn removed_secs(&self) -> f64 {
        self.removed_spans().iter().map(|s| s.len()).sum()
    }

    pub fn output_duration(&self) -> f64 {
        self.duration - self.removed_secs()
    }

    /// Map a source time to the trimmed timeline (None if it was cut).
    pub fn map_time(&self, t: f64) -> Option<f64> {
        let mut shift = 0.0;
        for r in self.removed_spans() {
            if t >= r.end {
                shift += r.len();
            } else if t >= r.start {
                return None;
            } else {
                break;
            }
        }
        Some(t - shift)
    }

    /// Words that survive, re-timed onto the trimmed timeline.
    pub fn retime_words(&self, words: &[Word]) -> Vec<Word> {
        let removed: std::collections::HashSet<usize> = self
            .cuts
            .iter()
            .filter(|c| c.active)
            .flat_map(|c| c.words.iter().copied())
            .collect();
        words
            .iter()
            .enumerate()
            .filter(|(i, _)| !removed.contains(i))
            .filter_map(|(_, w)| {
                let mid = (w.start + w.end) / 2.0;
                self.map_time(mid)?;
                let s = self.map_time(w.start).or_else(|| self.map_time(mid))?;
                let e = self.map_time(w.end).unwrap_or(s + w.duration().min(0.3));
                Some(Word {
                    start: s,
                    end: e.max(s),
                    ..w.clone()
                })
            })
            .collect()
    }

    /// ffmpeg `-filter_complex` graph that concatenates the kept segments.
    pub fn ffmpeg_filter(&self, has_video: bool) -> String {
        let keep = self.keep_segments();
        let mut f = String::new();
        for (i, s) in keep.iter().enumerate() {
            if has_video {
                f.push_str(&format!(
                    "[0:v]trim=start={:.3}:end={:.3},setpts=PTS-STARTPTS[v{i}];",
                    s.start, s.end
                ));
            }
            f.push_str(&format!(
                "[0:a]atrim=start={:.3}:end={:.3},asetpts=PTS-STARTPTS[a{i}];",
                s.start, s.end
            ));
        }
        for i in 0..keep.len() {
            if has_video {
                f.push_str(&format!("[v{i}]"));
            }
            f.push_str(&format!("[a{i}]"));
        }
        f.push_str(&format!(
            "concat=n={}:v={}:a=1{}[outa]",
            keep.len(),
            u8::from(has_video),
            if has_video { "[outv]" } else { "" }
        ));
        f
    }

    /// Render the trimmed media with the ffmpeg CLI.
    pub fn render(&self, input: &Path, output: &Path, has_video: bool) -> std::io::Result<()> {
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-nostdin", "-v", "error", "-y", "-i"])
            .arg(input)
            .args(["-filter_complex", &self.ffmpeg_filter(has_video)]);
        if has_video {
            cmd.args(["-map", "[outv]", "-c:v", "libx264", "-preset", "veryfast"]);
        }
        cmd.args(["-map", "[outa]", "-c:a", "aac"]).arg(output);
        let out = cmd.output()?;
        if !out.status.success() {
            return Err(std::io::Error::other(
                String::from_utf8_lossy(&out.stderr).to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(spec: &[(&str, f64, f64)]) -> Vec<Word> {
        spec.iter().map(|(t, s, e)| Word::new(t, *s, *e)).collect()
    }

    #[test]
    fn silence_is_cut_with_padding_and_restorable() {
        let w = seq(&[("hello", 0.0, 0.5), ("world", 2.5, 3.0)]);
        let mut p = plan(&w, 3.0, None, None, &TrimParams::default());
        assert_eq!(p.cuts.len(), 1);
        let c = &p.cuts[0];
        assert_eq!(c.reason, CutReason::Silence);
        assert!((c.start - 0.62).abs() < 1e-9 && (c.end - 2.38).abs() < 1e-9);
        assert!((p.output_duration() - (3.0 - 1.76)).abs() < 1e-9);
        assert!(p.restore(1));
        assert!((p.output_duration() - 3.0).abs() < 1e-9);
        assert!(!p.restore(99));
    }

    #[test]
    fn english_and_indic_fillers() {
        let w = seq(&[
            ("so", 0.0, 0.2),
            ("um", 0.4, 0.6),
            ("we", 0.8, 0.9),
            ("मतलब", 1.3, 1.6),
            ("start", 1.9, 2.2),
        ]);
        let p = plan(&w, 2.3, None, Some(Lang::Hi), &TrimParams::default());
        let fill: Vec<_> = p
            .cuts
            .iter()
            .filter(|c| c.reason == CutReason::Filler)
            .collect();
        assert_eq!(fill.len(), 2, "{:?}", p.cuts);
        assert!(fill.iter().all(|c| c.active));
        assert_eq!(fill[1].words, vec![3]);
    }

    #[test]
    fn soft_filler_inside_fluent_speech_is_only_proposed() {
        let w = seq(&[("i", 0.0, 0.1), ("like", 0.12, 0.3), ("pizza", 0.32, 0.7)]);
        let p = plan(&w, 0.8, None, None, &TrimParams::default());
        assert_eq!(p.cuts.len(), 1);
        assert!(!p.cuts[0].active);
    }

    #[test]
    fn stutter_and_false_start() {
        let w = seq(&[
            ("I", 0.0, 0.1),
            ("I", 0.15, 0.25),
            ("th-", 0.3, 0.4),
            ("think", 0.45, 0.7),
            ("so", 0.75, 0.9),
        ]);
        let p = plan(&w, 1.0, None, None, &TrimParams::default());
        let st: Vec<_> = p
            .cuts
            .iter()
            .filter(|c| c.reason == CutReason::Stutter)
            .collect();
        assert_eq!(st.len(), 2, "{:?}", p.cuts);
        assert!(st.iter().all(|c| c.active));
    }

    #[test]
    fn reduplication_is_proposed_not_applied() {
        let w = seq(&[("धीरे", 0.0, 0.3), ("धीरे", 0.32, 0.6), ("चलो", 0.65, 0.9)]);
        let p = plan(&w, 1.0, None, Some(Lang::Hi), &TrimParams::default());
        assert_eq!(p.cuts.len(), 1);
        assert!(!p.cuts[0].active);
    }

    #[test]
    fn repeated_take_keeps_last() {
        let txt = "so today we are going to so today we are going to talk about rust";
        let w: Vec<Word> = txt
            .split(' ')
            .enumerate()
            .map(|(i, t)| Word::new(t, i as f64 * 0.3, i as f64 * 0.3 + 0.25))
            .collect();
        let p = plan(&w, 5.0, None, None, &TrimParams::default());
        let rt: Vec<_> = p
            .cuts
            .iter()
            .filter(|c| c.reason == CutReason::RepeatedTake)
            .collect();
        assert_eq!(rt.len(), 1, "{:?}", p.cuts);
        assert_eq!(rt[0].words, (0..6).collect::<Vec<_>>());
        let kept = p.retime_words(&w);
        let text: Vec<&str> = kept.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text.join(" "), "so today we are going to talk about rust");
        assert!(kept[0].start.abs() < 1e-9);
    }

    #[test]
    fn map_time_and_keep_segments() {
        let mut p = TrimPlan {
            duration: 10.0,
            cuts: vec![],
        };
        p.cuts.push(Cut {
            id: 1,
            start: 2.0,
            end: 4.0,
            reason: CutReason::Silence,
            words: vec![],
            detail: String::new(),
            confidence: 1.0,
            active: true,
        });
        p.cuts.push(Cut {
            id: 2,
            start: 3.5,
            end: 5.0,
            reason: CutReason::Filler,
            words: vec![],
            detail: String::new(),
            confidence: 1.0,
            active: true,
        });
        assert_eq!(p.removed_spans(), vec![Span::new(2.0, 5.0)]);
        assert_eq!(
            p.keep_segments(),
            vec![Span::new(0.0, 2.0), Span::new(5.0, 10.0)]
        );
        assert_eq!(p.map_time(1.0), Some(1.0));
        assert_eq!(p.map_time(3.0), None);
        assert_eq!(p.map_time(6.0), Some(3.0));
        assert!(p
            .ffmpeg_filter(true)
            .contains("concat=n=2:v=1:a=1[outv][outa]"));
    }

    #[test]
    fn long_vad_silence_cut_even_when_word_timings_smear_over_it() {
        // ASR stretched "b" over a 2 s pause that the audio level shows is silent
        let w = seq(&[("a", 0.0, 1.0), ("b", 1.0, 3.6), ("c", 3.6, 4.0)]);
        let sil = [Span::new(1.2, 3.2)];
        let p = plan(&w, 4.0, Some(&sil), None, &TrimParams::default());
        assert_eq!(p.cuts.len(), 1);
        let c = &p.cuts[0];
        assert_eq!(c.reason, CutReason::Silence);
        assert!((c.start - 1.32).abs() < 1e-9 && (c.end - 3.08).abs() < 1e-9);
        assert!(c.confidence < 0.9);
        // short VAD silences are left to the word-gap rule
        let short = [Span::new(1.2, 1.9)];
        assert!(plan(&w, 4.0, Some(&short), None, &TrimParams::default())
            .cuts
            .is_empty());
    }

    #[test]
    fn vad_restricts_silence_cut() {
        let w = seq(&[("a", 0.0, 0.5), ("b", 3.0, 3.5)]);
        let sil = [Span::new(1.5, 2.5)];
        let p = plan(&w, 3.5, Some(&sil), None, &TrimParams::default());
        assert_eq!(p.cuts.len(), 1);
        assert_eq!((p.cuts[0].start, p.cuts[0].end), (1.5, 2.5));
    }

    #[test]
    fn render_trimmed_media_with_ffmpeg() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("in.mp4");
        let ok = Command::new("ffmpeg")
            .args([
                "-nostdin",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=size=160x90:rate=15:duration=4",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=300:duration=4",
                "-shortest",
                "-c:v",
                "libx264",
                "-c:a",
                "aac",
            ])
            .arg(&src)
            .status()
            .unwrap();
        assert!(ok.success());
        let mut p = TrimPlan {
            duration: 4.0,
            cuts: vec![],
        };
        p.cuts.push(Cut {
            id: 1,
            start: 1.0,
            end: 2.5,
            reason: CutReason::Silence,
            words: vec![],
            detail: String::new(),
            confidence: 1.0,
            active: true,
        });
        let out = dir.path().join("out.mp4");
        p.render(&src, &out, true).unwrap();
        let d = crate::audio::probe_duration(&out).unwrap();
        assert!((d - 2.5).abs() < 0.15, "duration {d}");
    }
}
