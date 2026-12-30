//! Subtitle export: SRT, WebVTT (with optional word-level cue timestamps)
//! and ASS (with per-word karaoke `\k` timing). The ASS style here is a plain
//! neutral default; designed caption styles are a later-stage renderer.

use crate::segment::Cue;
use crate::types::Word;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Srt,
    Vtt,
    Ass,
    Json,
}

impl Format {
    pub fn parse(s: &str) -> Option<Format> {
        Some(match s.to_ascii_lowercase().as_str() {
            "srt" => Format::Srt,
            "vtt" | "webvtt" => Format::Vtt,
            "ass" | "ssa" => Format::Ass,
            "json" => Format::Json,
            _ => return None,
        })
    }
    pub fn extension(self) -> &'static str {
        match self {
            Format::Srt => "srt",
            Format::Vtt => "vtt",
            Format::Ass => "ass",
            Format::Json => "json",
        }
    }
}

fn split_ms(t: f64) -> (u64, u64, u64, u64) {
    let ms = (t.max(0.0) * 1000.0).round() as u64;
    (
        ms / 3_600_000,
        (ms / 60_000) % 60,
        (ms / 1000) % 60,
        ms % 1000,
    )
}

pub fn ts_srt(t: f64) -> String {
    let (h, m, s, ms) = split_ms(t);
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

pub fn ts_vtt(t: f64) -> String {
    let (h, m, s, ms) = split_ms(t);
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

pub fn ts_ass(t: f64) -> String {
    let cs = (t.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}:{:02}.{:02}",
        cs / 360_000,
        (cs / 6000) % 60,
        (cs / 100) % 60,
        cs % 100
    )
}

pub fn to_srt(cues: &[Cue]) -> String {
    let mut s = String::new();
    for (i, c) in cues.iter().enumerate() {
        s.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            ts_srt(c.start),
            ts_srt(c.end),
            c.lines.join("\n")
        ));
    }
    s
}

/// WebVTT. With `words`, emits inline `<hh:mm:ss.mmm>` word timestamps
/// (karaoke-style highlighting in players that support it).
pub fn to_vtt(cues: &[Cue], words: Option<&[Word]>) -> String {
    let mut s = String::from("WEBVTT\n\n");
    for (i, c) in cues.iter().enumerate() {
        s.push_str(&format!(
            "{}\n{} --> {}\n",
            i + 1,
            ts_vtt(c.start),
            ts_vtt(c.end)
        ));
        match words {
            Some(ws) if c.last_word < ws.len() => {
                let mut line = String::new();
                for (k, w) in ws[c.first_word..=c.last_word].iter().enumerate() {
                    if k > 0 {
                        line.push(' ');
                        line.push_str(&format!("<{}>", ts_vtt(w.start)));
                    }
                    line.push_str(&vtt_escape(w.text.trim()));
                }
                s.push_str(&line);
            }
            _ => s.push_str(&vtt_escape(&c.lines.join("\n"))),
        }
        s.push_str("\n\n");
    }
    s
}

fn vtt_escape(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn ass_escape(t: &str) -> String {
    t.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AssOptions {
    pub width: u32,
    pub height: u32,
    pub font: String,
    pub font_size: u32,
    /// Emit `\k` karaoke tags per word.
    pub karaoke: bool,
}

impl Default for AssOptions {
    fn default() -> Self {
        Self {
            width: 1080,
            height: 1920,
            font: "Noto Sans".into(),
            font_size: 72,
            karaoke: true,
        }
    }
}

pub fn to_ass(cues: &[Cue], words: Option<&[Word]>, o: &AssOptions) -> String {
    let mut s = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: {w}\nPlayResY: {h}\nWrapStyle: 2\nScaledBorderAndShadow: yes\n\n\
[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
Style: Default,{font},{fs},&H00FFFFFF,&H0000FFFF,&H00000000,&H64000000,-1,0,0,0,100,100,0,0,1,4,1,2,60,60,{mv},1\n\n\
[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        w = o.width,
        h = o.height,
        font = o.font,
        fs = o.font_size,
        mv = o.height / 6
    );
    for c in cues {
        let text = match words {
            Some(ws) if o.karaoke && c.last_word < ws.len() => {
                let slice = &ws[c.first_word..=c.last_word];
                // place the line break where the cue's line break is
                let first_line_words = c
                    .lines
                    .first()
                    .map(|l| l.split_whitespace().count())
                    .unwrap_or(0);
                let mut t = String::new();
                for (k, w) in slice.iter().enumerate() {
                    let next_start = slice.get(k + 1).map(|n| n.start).unwrap_or(c.end);
                    let dur_cs = ((next_start - w.start).max(0.0) * 100.0).round() as u64;
                    if k > 0 {
                        t.push_str(if k == first_line_words && c.lines.len() > 1 {
                            "\\N"
                        } else {
                            " "
                        });
                    }
                    t.push_str(&format!("{{\\k{dur_cs}}}{}", ass_escape(w.text.trim())));
                }
                t
            }
            _ => c
                .lines
                .iter()
                .map(|l| ass_escape(l))
                .collect::<Vec<_>>()
                .join("\\N"),
        };
        s.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            ts_ass(c.start),
            ts_ass(c.end),
            text
        ));
    }
    s
}

/// Word-level JSON for editors/plugins.
pub fn to_json(cues: &[Cue], words: &[Word]) -> String {
    serde_json::to_string_pretty(&serde_json::json!({ "cues": cues, "words": words }))
        .unwrap_or_default()
}

/// Parse SRT back into (start, end, text) triples (round-trip tests, import).
pub fn parse_srt(s: &str) -> Vec<(f64, f64, String)> {
    fn t(x: &str) -> Option<f64> {
        let x = x.trim().replace(',', ".");
        let mut it = x.split(':');
        let h: f64 = it.next()?.parse().ok()?;
        let m: f64 = it.next()?.parse().ok()?;
        let s: f64 = it.next()?.parse().ok()?;
        Some(h * 3600.0 + m * 60.0 + s)
    }
    let mut out = vec![];
    for block in s.replace("\r\n", "\n").split("\n\n") {
        let lines: Vec<&str> = block.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.len() < 2 {
            continue;
        }
        let Some(tl) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let mut parts = lines[tl].split("-->");
        let (Some(a), Some(b)) = (parts.next(), parts.next()) else {
            continue;
        };
        if let (Some(a), Some(b)) = (t(a), t(b)) {
            out.push((a, b, lines[tl + 1..].join("\n")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment::{segment, SegmentParams};

    fn sample() -> (Vec<Word>, Vec<Cue>) {
        let w: Vec<Word> = "kya kar rahe ho aaj {tum} <b>"
            .split(' ')
            .enumerate()
            .map(|(i, t)| Word::new(t, 3661.0 + i as f64 * 0.4, 3661.0 + i as f64 * 0.4 + 0.35))
            .collect();
        let c = segment(&w, &SegmentParams::default());
        (w, c)
    }

    #[test]
    fn timestamps() {
        assert_eq!(ts_srt(3661.2345), "01:01:01,235");
        assert_eq!(ts_vtt(0.5), "00:00:00.500");
        assert_eq!(ts_ass(62.346), "0:01:02.35");
        assert_eq!(ts_srt(-1.0), "00:00:00,000");
    }

    #[test]
    fn srt_roundtrip() {
        let (_, c) = sample();
        let s = to_srt(&c);
        let back = parse_srt(&s);
        assert_eq!(back.len(), c.len());
        assert!((back[0].0 - c[0].start).abs() < 0.001);
        assert_eq!(back[0].2.replace('\n', " "), c[0].text());
    }

    #[test]
    fn vtt_word_timestamps_and_escaping() {
        let (w, c) = sample();
        let v = to_vtt(&c, Some(&w));
        assert!(v.starts_with("WEBVTT"));
        assert!(v.contains("<01:01:01.400>kar"));
        assert!(v.contains("&lt;b&gt;"));
    }

    #[test]
    fn ass_karaoke_and_escaping() {
        let (w, c) = sample();
        let a = to_ass(&c, Some(&w), &AssOptions::default());
        assert!(a.contains("[Events]"));
        assert!(a.contains("{\\k40}kya"));
        assert!(a.contains("\\{tum\\}"));
        assert_eq!(a.matches("Dialogue:").count(), c.len());
    }

    #[test]
    fn json_and_format_parse() {
        let (w, c) = sample();
        let j: serde_json::Value = serde_json::from_str(&to_json(&c, &w)).unwrap();
        assert_eq!(j["words"].as_array().unwrap().len(), w.len());
        assert_eq!(Format::parse("WebVTT"), Some(Format::Vtt));
        assert_eq!(Format::parse("doc"), None);
    }
}
