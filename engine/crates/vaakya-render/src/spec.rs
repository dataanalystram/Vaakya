//! Caption style specification (JSON). One spec drives the rasterizer (burn-in, captions-only video,
//! still previews) and the styled ASS export. All sizes are in `em` (multiples of the font size) or
//! fractions of the frame, so a style looks the same at 720p, 1080p and 4K.

use crate::color::Rgba;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    GenZ,
    Retro,
    Egyptian,
    Handwritten,
    Editorial,
    Minimal,
    Neon,
    BoldImpact,
    IndicFirst,
    Rainbow,
    SingAlong,
    Heritage,
    Cinematic,
    Podcast,
    News,
    Anime,
    Funny,
    Kids,
    World,
    Premium,
}

impl Group {
    pub const ALL: [Group; 20] = [
        Group::GenZ,
        Group::Retro,
        Group::Egyptian,
        Group::Handwritten,
        Group::Editorial,
        Group::Minimal,
        Group::Neon,
        Group::BoldImpact,
        Group::IndicFirst,
        Group::Rainbow,
        Group::SingAlong,
        Group::Heritage,
        Group::Cinematic,
        Group::Podcast,
        Group::News,
        Group::Anime,
        Group::Funny,
        Group::Kids,
        Group::World,
        Group::Premium,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Group::GenZ => "Gen Z",
            Group::Retro => "Retro & old-world",
            Group::Egyptian => "Egyptian-inspired display",
            Group::Handwritten => "Handwritten",
            Group::Editorial => "Editorial",
            Group::Minimal => "Minimal",
            Group::Neon => "Neon",
            Group::BoldImpact => "Bold impact",
            Group::IndicFirst => "Indic-first",
            Group::Rainbow => "Rainbow & colour blends",
            Group::SingAlong => "Bold sing-along highlight",
            Group::Heritage => "Ancient & heritage",
            Group::Cinematic => "Cinematic",
            Group::Podcast => "Podcast & talk",
            Group::News => "News & bulletin",
            Group::Anime => "Anime & manga",
            Group::Funny => "Funny & meme",
            Group::Kids => "Kids & cartoon",
            Group::World => "World styles",
            Group::Premium => "Premium",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Case {
    #[default]
    Keep,
    Upper,
    Lower,
    Title,
}

impl Case {
    pub fn apply(self, s: &str) -> String {
        match self {
            Case::Keep => s.to_string(),
            Case::Upper => s.to_uppercase(),
            Case::Lower => s.to_lowercase(),
            Case::Title => {
                let mut cs = s.chars();
                match cs.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
                    None => String::new(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FontSpec {
    /// Family name as listed in the font manifest (e.g. "Anton").
    pub family: String,
    /// 100..=900. Variable fonts get this on their `wght` axis; static families pick the nearest file.
    pub weight: u16,
    pub italic: bool,
    /// Font size as a fraction of the frame's shorter side (0.07 ≈ 76 px on a 1080-wide frame).
    pub size: f32,
    /// Families tried (in order) for words the main family cannot draw, before the automatic
    /// per-script Noto fallback.
    pub fallback: Vec<String>,
}

impl Default for FontSpec {
    fn default() -> Self {
        Self {
            family: "Inter".into(),
            weight: 700,
            italic: false,
            size: 0.068,
            fallback: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpectrumBy {
    #[default]
    Word,
    Char,
}

/// How glyphs are painted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Fill {
    Solid {
        color: Rgba,
    },
    /// True linear gradient across each line (angle in degrees, 0 = left→right, 90 = top→bottom).
    Gradient {
        colors: Vec<Rgba>,
        angle: f32,
    },
    /// Colours cycle per word (or per character) — "rainbow" when given a hue wheel.
    Spectrum {
        colors: Vec<Rgba>,
        by: SpectrumBy,
    },
    /// Two inks alternating word by word.
    Duotone {
        a: Rgba,
        b: Rgba,
    },
}

impl Default for Fill {
    fn default() -> Self {
        Fill::Solid { color: Rgba::WHITE }
    }
}

impl Fill {
    /// Representative colour (used by ASS export and contrast checks).
    pub fn primary(&self) -> Rgba {
        match self {
            Fill::Solid { color } => *color,
            Fill::Gradient { colors, .. } | Fill::Spectrum { colors, .. } => {
                colors.first().copied().unwrap_or(Rgba::WHITE)
            }
            Fill::Duotone { a, .. } => *a,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    pub color: Rgba,
    /// Width in em (0.08 = 8% of the font size).
    pub width: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub color: Rgba,
    pub dx: f32,
    pub dy: f32,
    /// Blur radius in em (0 = hard shadow).
    pub blur: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Glow {
    pub color: Rgba,
    /// Blur radius in em.
    pub radius: f32,
    /// How many times the blurred layer is stacked (1..=3) — neon tubes use 2–3.
    pub strength: u8,
}

/// Rounded plate behind a word or a whole line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plate {
    pub color: Rgba,
    /// Corner radius in em (0.5+ = pill).
    pub radius: f32,
    pub pad_x: f32,
    pub pad_y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ActiveWord {
    /// Colour of the word being spoken (None = keep fill).
    pub color: Option<Rgba>,
    /// Scale of the active word (1.0 = none).
    pub scale: f32,
    /// Plate behind the active word (pill highlight).
    pub plate: Option<Plate>,
    /// Underline bar under the active word.
    pub underline: Option<Rgba>,
}

impl Default for ActiveWord {
    fn default() -> Self {
        Self {
            color: None,
            scale: 1.0,
            plate: None,
            underline: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Display {
    /// Whole caption visible for its time.
    #[default]
    Cue,
    /// Words appear as they are spoken and stay.
    Build,
    /// Only the word being spoken (one big word).
    SingleWord,
}

/// Entrance of a caption (or of each word in Build/SingleWord display).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Enter {
    #[default]
    None,
    Fade,
    SlideUp,
    SlideDown,
    SlideLeft,
    Pop,
    Bounce,
    Zoom,
    /// Characters appear one after another across the caption.
    Typewriter,
    /// Each character rises and fades in, staggered.
    PerChar,
    /// Words step in one after another, each rising a little (staircase).
    Stairs,
    /// Words fly in from scattered offsets and settle into the line.
    Scatter,
}

/// What happens to the word being spoken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WordMotion {
    #[default]
    None,
    /// Quick scale overshoot at the word's start.
    Pop,
    /// Small hop.
    Bounce,
    /// Active colour sweeps left→right through the word over its duration (sing-along fill).
    Sweep,
    /// Word lifts slightly while active.
    Lift,
    /// A bright band of light glides across the active word.
    Shine,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Animation {
    pub enter: Enter,
    pub word: WordMotion,
    /// Entrance length in seconds.
    pub duration: f32,
    /// Fade-out at the end of a caption, seconds (0 = cut).
    pub exit_fade: f32,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            enter: Enter::None,
            word: WordMotion::None,
            duration: 0.18,
            exit_fade: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Position {
    /// Vertical centre of the caption block, 0 = top, 1 = bottom.
    pub y: f32,
    /// Horizontal centre, 0..1.
    pub x: f32,
    /// Max line width as a fraction of the frame width.
    pub max_width: f32,
    /// Keep the block out of the platform UI zones (top 10%, bottom 20%, right 12% on vertical video).
    pub safe_zone: bool,
    /// Slight tilt in degrees (sticker looks).
    pub rotate: f32,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            y: 0.70,
            x: 0.5,
            max_width: 0.84,
            safe_zone: true,
            rotate: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleSpec {
    pub id: String,
    pub name: String,
    pub group: Group,
    pub description: String,
    pub tags: Vec<String>,
    pub font: FontSpec,
    pub case: Case,
    /// Extra letter spacing in em.
    pub letter_spacing: f32,
    /// Line height as a multiple of the font size.
    pub line_height: f32,
    /// Extra word spacing in em.
    pub word_spacing: f32,
    pub fill: Fill,
    /// Colour for words not yet spoken (None = same as fill). Lets "read-along" styles dim upcoming words.
    pub upcoming: Option<Rgba>,
    pub active: ActiveWord,
    pub stroke: Option<Stroke>,
    pub shadow: Option<Shadow>,
    pub glow: Option<Glow>,
    /// Plate behind every line.
    pub line_plate: Option<Plate>,
    pub display: Display,
    pub animation: Animation,
    pub position: Position,
    /// Suggested words per caption for short-form ("max words per line" default in the editor).
    pub max_words: Option<usize>,
}

impl Default for StyleSpec {
    fn default() -> Self {
        Self {
            id: "plain".into(),
            name: "Plain".into(),
            group: Group::Minimal,
            description: String::new(),
            tags: vec![],
            font: FontSpec::default(),
            case: Case::Keep,
            letter_spacing: 0.0,
            line_height: 1.18,
            word_spacing: 0.0,
            fill: Fill::default(),
            upcoming: None,
            active: ActiveWord::default(),
            stroke: Some(Stroke {
                color: Rgba::BLACK,
                width: 0.06,
            }),
            shadow: None,
            glow: None,
            line_plate: None,
            display: Display::Cue,
            animation: Animation::default(),
            position: Position::default(),
            max_words: None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SpecError {
    #[error("invalid style: {0}")]
    Invalid(String),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

impl StyleSpec {
    pub fn validate(&self) -> Result<(), SpecError> {
        let bad = |m: &str| Err(SpecError::Invalid(format!("{}: {m}", self.id)));
        if self.id.is_empty() || self.name.is_empty() {
            return bad("id and name are required");
        }
        if !(0.01..=0.4).contains(&self.font.size) {
            return bad("font.size must be 0.01..0.4 of the short side");
        }
        if !(100..=1000).contains(&self.font.weight) {
            return bad("font.weight must be 100..1000");
        }
        if !(0.0..=1.0).contains(&self.position.y) || !(0.0..=1.0).contains(&self.position.x) {
            return bad("position must be 0..1");
        }
        if !(0.2..=1.0).contains(&self.position.max_width) {
            return bad("position.max_width must be 0.2..1");
        }
        match &self.fill {
            Fill::Gradient { colors, .. } | Fill::Spectrum { colors, .. } if colors.len() < 2 => {
                return bad("gradient/spectrum needs ≥2 colours")
            }
            _ => {}
        }
        if let Some(g) = &self.glow {
            if !(1..=3).contains(&g.strength) {
                return bad("glow.strength must be 1..3");
            }
        }
        if !(0.5..=2.5).contains(&self.active.scale) {
            return bad("active.scale must be 0.5..2.5");
        }
        Ok(())
    }

    /// Apply a JSON merge patch (RFC 7386) of user overrides from the text styling panel.
    pub fn with_overrides(&self, patch: &serde_json::Value) -> Result<StyleSpec, SpecError> {
        let mut v = serde_json::to_value(self)?;
        merge_patch(&mut v, patch);
        let s: StyleSpec = serde_json::from_value(v)?;
        s.validate()?;
        Ok(s)
    }
}

/// JSON merge patch (RFC 7386, except `null` sets the field to null so optional effects can be switched off).
pub fn merge_patch(target: &mut serde_json::Value, patch: &serde_json::Value) {
    use serde_json::Value;
    if let Value::Object(p) = patch {
        if !target.is_object() {
            *target = Value::Object(Default::default());
        }
        let t = target.as_object_mut().expect("object");
        for (k, v) in p {
            if v.is_null() {
                // explicit null clears an optional effect (stroke, glow, …) instead of restoring its default
                t.insert(k.clone(), Value::Null);
            } else {
                merge_patch(t.entry(k.clone()).or_insert(Value::Null), v);
            }
        }
    } else {
        *target = patch.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_validate_and_roundtrip() {
        let s = StyleSpec::default();
        s.validate().unwrap();
        let j = serde_json::to_string(&s).unwrap();
        let back: StyleSpec = serde_json::from_str(&j).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn overrides_merge_and_validate() {
        let s = StyleSpec::default();
        let o = s
            .with_overrides(
                &serde_json::json!({"font": {"size": 0.09}, "case": "upper", "stroke": null}),
            )
            .unwrap();
        assert_eq!(o.font.size, 0.09);
        assert_eq!(o.font.family, "Inter");
        assert_eq!(o.case, Case::Upper);
        assert!(o.stroke.is_none());
        assert!(s
            .with_overrides(&serde_json::json!({"font": {"size": 3.0}}))
            .is_err());
    }

    #[test]
    fn case_rules() {
        assert_eq!(Case::Upper.apply("namaste"), "NAMASTE");
        assert_eq!(Case::Title.apply("namaste"), "Namaste");
        assert_eq!(Case::Upper.apply("नमस्ते"), "नमस्ते");
    }
}
