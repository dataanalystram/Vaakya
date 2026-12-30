use serde::{Deserialize, Serialize};

/// One recognised word with absolute times in seconds on the source timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub text: String,
    pub start: f64,
    pub end: f64,
    /// Recogniser confidence in 0..=1 (1.0 when unknown).
    #[serde(default = "one")]
    pub prob: f32,
}

fn one() -> f32 {
    1.0
}

impl Word {
    pub fn new(text: &str, start: f64, end: f64) -> Self {
        Self {
            text: text.to_string(),
            start,
            end,
            prob: 1.0,
        }
    }

    pub fn duration(&self) -> f64 {
        (self.end - self.start).max(0.0)
    }
}

/// Output of an ASR pass.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Transcript {
    /// ISO 639-1 code as reported/forced (e.g. "hi", "te", "en").
    pub language: String,
    pub words: Vec<Word>,
    /// Duration of the submitted audio in seconds (the metered quantity).
    pub duration: f64,
}

impl Transcript {
    pub fn text(&self) -> String {
        self.words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A half-open time range `[start, end)` in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub start: f64,
    pub end: f64,
}

impl Span {
    pub fn new(start: f64, end: f64) -> Self {
        Self { start, end }
    }
    pub fn len(&self) -> f64 {
        (self.end - self.start).max(0.0)
    }
    pub fn is_empty(&self) -> bool {
        self.len() <= 0.0
    }
}
