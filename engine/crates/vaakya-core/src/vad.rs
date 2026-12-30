//! Energy-based voice-activity detection with an adaptive noise floor.
//!
//! Deliberately simple and dependency-free: 20 ms frames, RMS in dBFS,
//! threshold = max(noise floor + margin, absolute floor), with hangover.
//! Good enough to find dead air for Auto Trim; ASR word gaps refine it.

use crate::config::SAMPLE_RATE;
use crate::types::Span;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VadParams {
    pub frame_ms: u32,
    /// dB above the estimated noise floor that counts as speech.
    pub margin_db: f32,
    /// Never treat frames quieter than this as speech.
    pub abs_floor_db: f32,
    /// Frames louder than this are always speech, even when the adaptive
    /// floor is high (recordings with almost no silence).
    pub loud_db: f32,
    /// Speech shorter than this is ignored (clicks).
    pub min_speech_s: f64,
    /// Silences shorter than this are bridged.
    pub min_silence_s: f64,
}

impl Default for VadParams {
    fn default() -> Self {
        Self {
            frame_ms: 20,
            margin_db: 12.0,
            abs_floor_db: -50.0,
            loud_db: -35.0,
            min_speech_s: 0.08,
            min_silence_s: 0.25,
        }
    }
}

/// RMS level per frame in dBFS.
pub fn frame_db(samples: &[f32], frame_ms: u32) -> Vec<f32> {
    let n = (SAMPLE_RATE * frame_ms / 1000) as usize;
    samples
        .chunks(n.max(1))
        .map(|c| {
            let e = c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32;
            10.0 * (e.max(1e-12)).log10()
        })
        .collect()
}

/// Speech regions of a 16 kHz buffer.
pub fn speech_spans(samples: &[f32], p: &VadParams) -> Vec<Span> {
    let db = frame_db(samples, p.frame_ms);
    if db.is_empty() {
        return vec![];
    }
    let mut sorted = db.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let floor = sorted[sorted.len() / 10];
    let thr = (floor + p.margin_db).clamp(p.abs_floor_db, p.loud_db.max(p.abs_floor_db));
    let fs = p.frame_ms as f64 / 1000.0;
    let total = samples.len() as f64 / SAMPLE_RATE as f64;

    let mut spans: Vec<Span> = vec![];
    let mut cur: Option<f64> = None;
    for (i, &d) in db.iter().enumerate() {
        let t = i as f64 * fs;
        match (d >= thr, cur) {
            (true, None) => cur = Some(t),
            (false, Some(s)) => {
                spans.push(Span::new(s, t));
                cur = None;
            }
            _ => {}
        }
    }
    if let Some(s) = cur {
        spans.push(Span::new(s, total));
    }
    // bridge short silences
    let mut merged: Vec<Span> = vec![];
    for s in spans {
        if let Some(last) = merged.last_mut() {
            if s.start - last.end < p.min_silence_s {
                last.end = s.end;
                continue;
            }
        }
        merged.push(s);
    }
    merged.retain(|s| s.len() >= p.min_speech_s);
    merged
}

/// Complement of speech spans within `[0, total)`: the silences.
pub fn silence_spans(samples: &[f32], p: &VadParams) -> Vec<Span> {
    let total = samples.len() as f64 / SAMPLE_RATE as f64;
    let speech = speech_spans(samples, p);
    let mut out = vec![];
    let mut t = 0.0;
    for s in &speech {
        if s.start - t >= p.min_silence_s {
            out.push(Span::new(t, s.start));
        }
        t = s.end;
    }
    if total - t >= p.min_silence_s {
        out.push(Span::new(t, total));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(sec: f64, amp: f32) -> Vec<f32> {
        let n = (sec * SAMPLE_RATE as f64) as usize;
        (0..n)
            .map(|i| {
                (i as f32 * 2.0 * std::f32::consts::PI * 220.0 / SAMPLE_RATE as f32).sin() * amp
            })
            .collect()
    }

    fn noise(sec: f64, amp: f32) -> Vec<f32> {
        // deterministic LCG noise
        let n = (sec * SAMPLE_RATE as f64) as usize;
        let mut x: u32 = 12345;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((x >> 16) as f32 / 32768.0 - 1.0) * amp
            })
            .collect()
    }

    #[test]
    fn finds_tone_between_silences() {
        let mut s = noise(1.0, 0.001);
        s.extend(tone(1.5, 0.3));
        s.extend(noise(1.0, 0.001));
        s.extend(tone(0.5, 0.3));
        let sp = speech_spans(&s, &VadParams::default());
        assert_eq!(sp.len(), 2, "{sp:?}");
        assert!((sp[0].start - 1.0).abs() < 0.05);
        assert!((sp[0].end - 2.5).abs() < 0.05);
        let si = silence_spans(&s, &VadParams::default());
        assert_eq!(si.len(), 2);
        assert!((si[1].len() - 1.0).abs() < 0.06);
    }

    #[test]
    fn bridges_short_gaps_and_handles_empty() {
        let mut s = tone(0.5, 0.3);
        s.extend(noise(0.1, 0.0005));
        s.extend(tone(0.5, 0.3));
        assert_eq!(speech_spans(&s, &VadParams::default()).len(), 1);
        assert!(speech_spans(&[], &VadParams::default()).is_empty());
    }
}
