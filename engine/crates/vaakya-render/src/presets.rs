//! The built-in style library: original designs with original names (see reports/CLEANROOM.md §2.1 — no
//! competitor names, colours or layouts). Colour systems: spectrum, duotone, neon, earthy, mono.

use crate::color::{c, Rgba};
use crate::spec::*;

/// Colour tokens (original palettes).
pub mod palette {
    pub const SPECTRUM_WARM: [&str; 4] = ["#FF6B5A", "#FFB238", "#E9F24A", "#8BE36B"];
    pub const SPECTRUM_COOL: [&str; 4] = ["#3DE0F2", "#5AA9FF", "#8E7CFF", "#C86BFA"];
    pub const HOLI: [&str; 6] = [
        "#FF3D7F", "#FF9F1C", "#FFE14D", "#2EC4B6", "#3A86FF", "#9B5DE5",
    ];
    pub const SAFFRON: &str = "#FF9933";
    pub const INK: &str = "#14213D";
    pub const TEAL: &str = "#1FB5A8";
    pub const BLUSH: &str = "#FFB3C1";
    pub const ULTRAVIOLET: &str = "#B967FF";
    pub const ACID: &str = "#C6FF3D";
    pub const TERRACOTTA: &str = "#D3643B";
    pub const INDIGO: &str = "#2E3A8C";
    pub const HALDI: &str = "#F6C324";
    pub const KHADI: &str = "#F4EDE0";
    pub const LAPIS: &str = "#1E4FA3";
    pub const GOLD: &str = "#E7B53C";
    pub const PAPYRUS: &str = "#E9DCB5";
}
use palette as pl;

mod more;
mod world;

fn base(
    id: &str,
    name: &str,
    group: Group,
    family: &str,
    weight: u16,
    size: f32,
    desc: &str,
) -> StyleSpec {
    StyleSpec {
        id: id.into(),
        name: name.into(),
        group,
        description: desc.into(),
        font: FontSpec {
            family: family.into(),
            weight,
            size,
            ..FontSpec::default()
        },
        ..StyleSpec::default()
    }
}

fn stroke(col: &str, w: f32) -> Option<Stroke> {
    Some(Stroke {
        color: c(col),
        width: w,
    })
}
fn shadow(col: &str, dx: f32, dy: f32, blur: f32) -> Option<Shadow> {
    Some(Shadow {
        color: c(col),
        dx,
        dy,
        blur,
    })
}
fn glow(col: &str, r: f32, s: u8) -> Option<Glow> {
    Some(Glow {
        color: c(col),
        radius: r,
        strength: s,
    })
}
fn plate(col: &str, radius: f32, px: f32, py: f32) -> Option<Plate> {
    Some(Plate {
        color: c(col),
        radius,
        pad_x: px,
        pad_y: py,
    })
}
fn solid(col: &str) -> Fill {
    Fill::Solid { color: c(col) }
}
fn grad(cols: &[&str], angle: f32) -> Fill {
    Fill::Gradient {
        colors: cols.iter().map(|h| c(h)).collect(),
        angle,
    }
}
fn spectrum(cols: &[&str], by: SpectrumBy) -> Fill {
    Fill::Spectrum {
        colors: cols.iter().map(|h| c(h)).collect(),
        by,
    }
}
fn anim(enter: Enter, word: WordMotion, d: f32) -> Animation {
    Animation {
        enter,
        word,
        duration: d,
        exit_fade: 0.0,
    }
}
fn active(color: Option<&str>, scale: f32) -> ActiveWord {
    ActiveWord {
        color: color.map(c),
        scale,
        ..ActiveWord::default()
    }
}
fn tags(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| s.to_string()).collect()
}

/// Every built-in preset (stable ids; names may be reworded later without breaking saved projects).
pub fn all() -> Vec<StyleSpec> {
    use Group::*;
    let mut v: Vec<StyleSpec> = vec![];
    let mut add = |s: StyleSpec| v.push(s);

    // ───────────── Gen Z ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        active: active(Some(pl::ACID), 1.12),
        stroke: stroke("#111111", 0.09),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.16),
        max_words: Some(3),
        tags: tags(&["reels", "punchy", "word-highlight"]),
        ..base(
            "chai-break",
            "Chai Break",
            GenZ,
            "Anton",
            400,
            0.085,
            "Tall condensed caps, acid-lime word pop.",
        )
    });
    add(StyleSpec {
        case: Case::Lower,
        fill: solid("#111111"),
        line_plate: plate("#FFFFFF", 0.22, 0.28, 0.12),
        active: active(Some("#FF3D7F"), 1.0),
        stroke: None,
        position: Position {
            rotate: -3.0,
            ..Position::default()
        },
        animation: anim(Enter::Pop, WordMotion::None, 0.2),
        max_words: Some(4),
        tags: tags(&["sticker", "tilt", "plate"]),
        ..base(
            "sticker-bomb",
            "Sticker Bomb",
            GenZ,
            "Bagel Fat One",
            400,
            0.07,
            "Tilted white sticker plate, pink spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#F2F2F2"),
        shadow: shadow("#FF2E63", 0.06, 0.0, 0.0),
        glow: glow("#08D9D6", 0.05, 1),
        stroke: None,
        animation: anim(Enter::Zoom, WordMotion::None, 0.12),
        max_words: Some(3),
        tags: tags(&["glitch", "rgb-split"]),
        ..base(
            "glitch-bhai",
            "Glitch Bhai",
            GenZ,
            "Rubik Glitch",
            400,
            0.075,
            "RGB-split glitch caps.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        shadow: shadow("#000000", 0.08, 0.08, 0.0),
        active: active(Some("#FFD23F"), 1.0),
        stroke: stroke("#000000", 0.06),
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        max_words: Some(3),
        tags: tags(&["8-bit", "pixel", "gaming"]),
        ..base(
            "pixel-arcade",
            "Pixel Arcade",
            GenZ,
            "Press Start 2P",
            400,
            0.048,
            "8-bit pixel type that types itself out.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#2F80ED", 0.55, 0.45, 0.18),
        stroke: None,
        display: Display::Build,
        animation: anim(Enter::Pop, WordMotion::None, 0.18),
        max_words: Some(5),
        tags: tags(&["chat-bubble", "conversational"]),
        ..base(
            "group-chat",
            "Group Chat",
            GenZ,
            "Figtree",
            700,
            0.056,
            "Blue message-bubble plate; words land as spoken.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&pl::SPECTRUM_WARM, 0.0),
        stroke: stroke("#1B1B1B", 0.08),
        animation: anim(Enter::SlideUp, WordMotion::Lift, 0.2),
        max_words: Some(3),
        tags: tags(&["gradient", "warm"]),
        ..base(
            "main-character",
            "Main Character",
            GenZ,
            "Dela Gothic One",
            400,
            0.07,
            "Warm spectrum gradient across the line.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFF4F8"),
        stroke: stroke("#7B4BFF", 0.11),
        active: active(Some("#FFD6E8"), 1.15),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.35),
        max_words: Some(3),
        tags: tags(&["bubbly", "cute", "bounce"]),
        ..base(
            "bubble-tea",
            "Bubble Tea",
            GenZ,
            "Rubik Bubbles",
            400,
            0.072,
            "Puffy bubble letters with a bouncy beat.",
        )
    });
    add(StyleSpec {
        case: Case::Lower,
        fill: solid("#EDEDED"),
        upcoming: Some(c("#FFFFFF59")),
        active: active(Some("#FFFFFF"), 1.0),
        stroke: None,
        shadow: shadow("#000000B3", 0.0, 0.04, 0.12),
        tags: tags(&["read-along", "soft"]),
        ..base(
            "lowkey-loud",
            "Lowkey Loud",
            GenZ,
            "Syne",
            700,
            0.06,
            "Lower-case read-along: upcoming words ghosted.",
        )
    });

    // ───────────── Retro & old-world ─────────────
    add(StyleSpec {
        fill: solid("#FFF1D6"),
        stroke: stroke("#8C3B1E", 0.07),
        shadow: shadow("#3B1F12", 0.07, 0.07, 0.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["70s", "warm", "postcard"]),
        ..base(
            "postcard-1975",
            "Postcard 1975",
            Retro,
            "Limelight",
            400,
            0.064,
            "Seventies postcard lettering with a hard brown shadow.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#E8FFE8"),
        glow: glow("#7CFF8A", 0.12, 1),
        stroke: None,
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        tags: tags(&["crt", "terminal"]),
        ..base(
            "old-telly",
            "Old Telly",
            Retro,
            "VT323",
            400,
            0.075,
            "Phosphor-green CRT glow.",
        )
    });
    add(StyleSpec {
        fill: solid("#1E1E1E"),
        line_plate: plate("#F6F0E1", 0.05, 0.3, 0.14),
        stroke: None,
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        tags: tags(&["typewriter", "diary", "paper"]),
        ..base(
            "typewriter-diary",
            "Typewriter Diary",
            Retro,
            "Space Mono",
            700,
            0.048,
            "Mono type on a paper strip, keys strike as spoken.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#F9E7A1", pl::GOLD, "#A8781E"], 90.0),
        stroke: stroke("#3A2608", 0.05),
        shadow: shadow("#000000AA", 0.0, 0.05, 0.1),
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["gold", "illuminated", "manuscript"]),
        ..base(
            "manuscript-gold",
            "Manuscript Gold",
            Retro,
            "Cinzel Decorative",
            700,
            0.058,
            "Gilded vertical gradient on carved capitals.",
        )
    });
    add(StyleSpec {
        fill: solid("#F5EBDD"),
        stroke: stroke("#2B1B12", 0.06),
        active: active(Some("#E0B25A"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["blackletter", "gothic"]),
        ..base(
            "gothic-quill",
            "Gothic Quill",
            Retro,
            "UnifrakturMaguntia",
            400,
            0.068,
            "Blackletter with candle-gold spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: spectrum(
            &["#FF5DA2", "#FFC93C", "#6EE7F9", "#C084FC"],
            SpectrumBy::Char,
        ),
        stroke: stroke("#140A1F", 0.06),
        glow: glow("#FF5DA2", 0.15, 1),
        animation: anim(Enter::PerChar, WordMotion::None, 0.22),
        tags: tags(&["disco", "per-char", "spectrum"]),
        ..base(
            "disco-ball-79",
            "Disco Ball 79",
            Retro,
            "Monoton",
            400,
            0.06,
            "Per-letter disco colours that rise in one by one.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#000000CC", 0.0, 0.5, 0.2),
        stroke: None,
        animation: Animation {
            enter: Enter::Fade,
            word: WordMotion::None,
            duration: 0.25,
            exit_fade: 0.2,
        },
        tags: tags(&["silent-film", "intertitle"]),
        ..base(
            "cinema-slide",
            "Cinema Slide",
            Retro,
            "IM Fell English",
            400,
            0.058,
            "Silent-film intertitle card.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FBEFD5"),
        stroke: stroke("#5A2E0E", 0.08),
        shadow: shadow("#5A2E0E", 0.0, 0.1, 0.0),
        animation: anim(Enter::SlideDown, WordMotion::None, 0.22),
        tags: tags(&["western", "wood-type"]),
        ..base(
            "saloon-poster",
            "Saloon Poster",
            Retro,
            "Rye",
            400,
            0.062,
            "Wood-type poster caps with a deep drop.",
        )
    });

    // ───────────── Egyptian-inspired display ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid(pl::PAPYRUS),
        stroke: stroke("#2A1A0A", 0.08),
        active: active(Some(pl::GOLD), 1.06),
        animation: anim(Enter::SlideUp, WordMotion::Lift, 0.2),
        tags: tags(&["slab", "sand", "temple"]),
        ..base(
            "scarab-slab",
            "Scarab Slab",
            Egyptian,
            "Alfa Slab One",
            400,
            0.064,
            "Heavy slab serif in sandstone with gold spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.12,
        fill: solid("#F7E9C6"),
        stroke: None,
        shadow: shadow("#00000099", 0.03, 0.05, 0.06),
        animation: anim(Enter::Fade, WordMotion::None, 0.4),
        tags: tags(&["carved", "caps", "tracking"]),
        ..base(
            "temple-caps",
            "Temple Caps",
            Egyptian,
            "Marcellus SC",
            400,
            0.058,
            "Widely tracked carved capitals.",
        )
    });
    add(StyleSpec {
        fill: solid("#2B1D0E"),
        line_plate: plate(pl::PAPYRUS, 0.12, 0.35, 0.14),
        stroke: None,
        active: active(Some("#A0461E"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["papyrus", "plate"]),
        ..base(
            "reed-paper",
            "Reed Paper",
            Egyptian,
            "Rokkitt",
            700,
            0.06,
            "Ink on a papyrus strip; spoken word in ochre.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FFE08A", "#F59E0B", "#B45309"], 90.0),
        stroke: stroke("#3B1A00", 0.07),
        glow: glow("#F59E0B", 0.2, 1),
        animation: anim(Enter::Zoom, WordMotion::None, 0.25),
        tags: tags(&["sun", "gold-gradient"]),
        ..base(
            "sun-disc",
            "Sun Disc",
            Egyptian,
            "Bevan",
            400,
            0.06,
            "Sun-gold gradient with a warm halo.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.06,
        fill: solid(pl::GOLD),
        line_plate: plate(pl::LAPIS, 0.08, 0.35, 0.16),
        stroke: None,
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.22),
        tags: tags(&["lapis", "gold", "band"]),
        ..base(
            "lapis-band",
            "Lapis Band",
            Egyptian,
            "Federo",
            400,
            0.056,
            "Gold caps on a lapis-blue band.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#1A1208", 0.1),
        active: active(Some("#E7B53C"), 1.0),
        display: Display::SingleWord,
        animation: anim(Enter::Pop, WordMotion::None, 0.16),
        max_words: Some(1),
        tags: tags(&["one-word", "monumental"]),
        ..base(
            "obelisk-stack",
            "Obelisk Stack",
            Egyptian,
            "Holtwood One SC",
            400,
            0.075,
            "One monumental word at a time.",
        )
    });

    // ───────────── Handwritten ─────────────
    add(StyleSpec {
        fill: solid("#1F2A44"),
        line_plate: plate("#FFF9E6", 0.08, 0.3, 0.12),
        stroke: None,
        active: active(Some("#D7263D"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["notes", "pen", "paper"]),
        ..base(
            "margin-notes",
            "Margin Notes",
            Handwritten,
            "Caveat",
            700,
            0.075,
            "Pen notes on cream paper; spoken word in red ink.",
        )
    });
    add(StyleSpec {
        fill: solid("#F3F3EE"),
        line_plate: plate("#263D35E6", 0.06, 0.35, 0.15),
        stroke: None,
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        tags: tags(&["chalk", "classroom", "education"]),
        ..base(
            "chalkboard",
            "Chalkboard",
            Handwritten,
            "Patrick Hand",
            400,
            0.068,
            "Chalk on a green board — great for explainers.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#00000099", 0.0, 0.04, 0.12),
        active: active(Some("#FFC2D1"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.4),
        tags: tags(&["script", "romantic", "wedding"]),
        ..base(
            "love-letter",
            "Love Letter",
            Handwritten,
            "Great Vibes",
            400,
            0.085,
            "Flowing script with a soft shadow.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#111111"),
        line_plate: plate("#FFE14D", 0.1, 0.25, 0.1),
        stroke: None,
        position: Position {
            rotate: -2.0,
            ..Position::default()
        },
        animation: anim(Enter::Pop, WordMotion::None, 0.2),
        max_words: Some(4),
        tags: tags(&["marker", "highlighter"]),
        ..base(
            "marker-doodle",
            "Marker Doodle",
            Handwritten,
            "Permanent Marker",
            400,
            0.06,
            "Marker caps on a highlighter swipe.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#1E3A8A", 0.08),
        active: active(None, 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["notebook", "blue-ink"]),
        ..base(
            "notebook-ink",
            "Notebook Ink",
            Handwritten,
            "Kalam",
            700,
            0.065,
            "Kalam handwriting with a blue-ink outline (covers Devanagari).",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        line_plate: plate("#E63946", 0.06, 0.35, 0.12),
        stroke: None,
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.2),
        tags: tags(&["brush", "banner"]),
        ..base(
            "brush-banner",
            "Brush Banner",
            Handwritten,
            "Kaushan Script",
            400,
            0.064,
            "Brush script on a red banner.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#00000080", 0.04),
        active: ActiveWord {
            underline: Some(c("#FFD166")),
            ..ActiveWord::default()
        },
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["signature", "underline"]),
        ..base(
            "signature-swirl",
            "Signature Swirl",
            Handwritten,
            "Yellowtail",
            400,
            0.075,
            "Signature script, a gold stroke under the spoken word.",
        )
    });

    // ───────────── Editorial ─────────────
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#000000B3", 0.0, 0.03, 0.14),
        active: active(Some("#FFD08A"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["serif", "headline"]),
        ..base(
            "headline-serif",
            "Headline Serif",
            Editorial,
            "Playfair Display",
            800,
            0.062,
            "Magazine headline serif with a soft lift.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#000000A6", 0.18, 0.28, 0.1),
        stroke: None,
        position: Position {
            y: 0.82,
            max_width: 0.88,
            safe_zone: true,
            ..Position::default()
        },
        tags: tags(&["subtitle", "accessible", "long-form"]),
        ..base(
            "quiet-subtitle",
            "Quiet Subtitle",
            Editorial,
            "Atkinson Hyperlegible",
            700,
            0.042,
            "Accessible film-style subtitle on a soft plate.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#00000099", 0.0, 0.03, 0.1),
        font: FontSpec {
            family: "Instrument Serif".into(),
            weight: 400,
            italic: true,
            size: 0.07,
            fallback: vec![],
        },
        active: active(Some("#F4A261"), 1.0),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.25),
        tags: tags(&["italic", "elegant"]),
        ..base(
            "op-ed",
            "Op-Ed",
            Editorial,
            "Instrument Serif",
            400,
            0.07,
            "Italic display serif, apricot spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.08,
        fill: solid("#111111"),
        line_plate: plate("#FFFFFF", 0.0, 0.3, 0.12),
        stroke: None,
        position: Position {
            y: 0.75,
            x: 0.5,
            ..Position::default()
        },
        tags: tags(&["label", "museum", "clean"]),
        ..base(
            "gallery-label",
            "Gallery Label",
            Editorial,
            "DM Sans",
            700,
            0.04,
            "Museum wall-label: small tracked caps on white.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        upcoming: Some(c("#FFFFFF66")),
        stroke: stroke("#000000", 0.04),
        animation: anim(Enter::Fade, WordMotion::None, 0.2),
        tags: tags(&["serif", "read-along"]),
        ..base(
            "sunday-paper",
            "Sunday Paper",
            Editorial,
            "Fraunces",
            700,
            0.06,
            "Soft serif read-along.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFF8EC"),
        stroke: None,
        shadow: shadow("#000000A6", 0.0, 0.04, 0.12),
        font: FontSpec {
            family: "Bodoni Moda".into(),
            weight: 700,
            italic: false,
            size: 0.064,
            fallback: vec![],
        },
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["fashion", "didone"]),
        ..base(
            "ivory-serif",
            "Ivory Serif",
            Editorial,
            "Bodoni Moda",
            700,
            0.064,
            "High-contrast fashion Didone in ivory.",
        )
    });
    add(StyleSpec {
        fill: solid("#EDEDED"),
        stroke: None,
        line_plate: plate("#1B1B1BCC", 0.12, 0.25, 0.08),
        position: Position {
            y: 0.86,
            max_width: 0.9,
            ..Position::default()
        },
        tags: tags(&["small", "documentary"]),
        ..base(
            "footnote",
            "Footnote",
            Editorial,
            "Source Serif 4",
            600,
            0.036,
            "Small documentary subtitle.",
        )
    });

    // ───────────── Minimal ─────────────
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.07),
        tags: tags(&["default", "safe"]),
        ..base(
            "plain-speak",
            "Plain Speak",
            Minimal,
            "Inter",
            700,
            0.058,
            "Clean white sans with a thin outline — works on any footage.",
        )
    });
    add(StyleSpec {
        fill: solid("#F5F5F5"),
        upcoming: Some(c("#9CA3AF")),
        stroke: None,
        shadow: shadow("#00000080", 0.0, 0.03, 0.1),
        tags: tags(&["read-along", "gray"]),
        ..base(
            "soft-gray",
            "Soft Gray",
            Minimal,
            "Geist",
            600,
            0.056,
            "Upcoming words in gray, spoken in white.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#000000B3", 0.0, 0.02, 0.08),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["light", "airy"]),
        ..base(
            "hairline",
            "Hairline",
            Minimal,
            "Manrope",
            300,
            0.06,
            "Light-weight sans, barely there.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.05),
        active: ActiveWord {
            underline: Some(c("#38BDF8")),
            ..ActiveWord::default()
        },
        tags: tags(&["underline", "tutorial"]),
        ..base(
            "underline-cue",
            "Underline Cue",
            Minimal,
            "Plus Jakarta Sans",
            700,
            0.056,
            "A sky-blue bar tracks the spoken word.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#111827D9", 0.14, 0.3, 0.12),
        stroke: None,
        position: Position {
            y: 0.78,
            x: 0.5,
            max_width: 0.8,
            ..Position::default()
        },
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        tags: tags(&["lower-third", "interview"]),
        ..base(
            "lower-third-lite",
            "Lower Third Lite",
            Minimal,
            "Onest",
            600,
            0.044,
            "Interview lower-third plate.",
        )
    });
    add(StyleSpec {
        case: Case::Lower,
        fill: solid("#E5E7EB"),
        active: active(Some("#FFFFFF"), 1.0),
        upcoming: Some(c("#6B7280")),
        stroke: None,
        shadow: shadow("#000000", 0.0, 0.02, 0.06),
        tags: tags(&["mono", "dev", "tech"]),
        ..base(
            "mono-memo",
            "Mono Memo",
            Minimal,
            "JetBrains Mono",
            600,
            0.046,
            "Monospace memo for tech explainers.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#000000CC", 0.0, 0.0, 0.18),
        animation: Animation {
            enter: Enter::Fade,
            word: WordMotion::None,
            duration: 0.3,
            exit_fade: 0.25,
        },
        tags: tags(&["soft", "calm", "vlog"]),
        ..base(
            "whisper-white",
            "Whisper White",
            Minimal,
            "Figtree",
            500,
            0.054,
            "Soft-shadow white that fades in and out.",
        )
    });

    // ───────────── Neon ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFF0FA"),
        stroke: None,
        glow: glow("#FF2BD6", 0.22, 2),
        active: active(Some("#FFFFFF"), 1.08),
        animation: anim(Enter::Fade, WordMotion::Pop, 0.15),
        tags: tags(&["neon", "pink", "festival"]),
        ..base(
            "neon-mela",
            "Neon Mela",
            Neon,
            "Righteous",
            400,
            0.064,
            "Hot-pink fairground neon.",
        )
    });
    add(StyleSpec {
        fill: spectrum(
            &["#FFD166", "#06D6A0", "#EF476F", "#118AB2"],
            SpectrumBy::Word,
        ),
        stroke: None,
        glow: glow("#FFFFFF", 0.14, 1),
        animation: anim(Enter::Pop, WordMotion::None, 0.15),
        tags: tags(&["neon", "market", "multicolour"]),
        ..base(
            "night-bazaar",
            "Night Bazaar",
            Neon,
            "Lilita One",
            400,
            0.066,
            "Market-stall neon in four colours.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid(pl::ACID),
        stroke: stroke("#0B0F00", 0.05),
        glow: glow(pl::ACID, 0.2, 2),
        animation: anim(Enter::SlideDown, WordMotion::None, 0.15),
        tags: tags(&["acid", "green", "rave"]),
        ..base(
            "acid-rain",
            "Acid Rain",
            Neon,
            "Russo One",
            400,
            0.062,
            "Acid-green rave neon.",
        )
    });
    add(StyleSpec {
        fill: solid("#F4E9FF"),
        stroke: None,
        glow: glow(pl::ULTRAVIOLET, 0.25, 3),
        active: active(Some("#FFFFFF"), 1.0),
        upcoming: Some(c("#B967FF99")),
        tags: tags(&["purple", "uv", "night"]),
        ..base(
            "ultraviolet",
            "Ultraviolet",
            Neon,
            "Space Grotesk",
            700,
            0.06,
            "Deep UV glow; upcoming words dim violet.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#00F5D4", "#00BBF9", "#9B5DE5"], 0.0),
        stroke: None,
        glow: glow("#00BBF9", 0.18, 2),
        animation: anim(Enter::Zoom, WordMotion::None, 0.18),
        tags: tags(&["cyber", "gradient"]),
        ..base(
            "cyber-chai",
            "Cyber Chai",
            Neon,
            "Unbounded",
            800,
            0.052,
            "Cyan-to-violet cyber gradient.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#7DD3FC", 0.04),
        glow: glow("#38BDF8", 0.3, 2),
        animation: anim(Enter::Fade, WordMotion::None, 0.12),
        tags: tags(&["tube", "cool-white"]),
        ..base(
            "tube-light",
            "Tube Light",
            Neon,
            "Poiret One",
            400,
            0.068,
            "Thin cool-white tube with a blue hum.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#FF006E", 0.06),
        glow: glow("#FF006E", 0.2, 2),
        active: active(Some("#FFBE0B"), 1.1),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.15),
        max_words: Some(3),
        tags: tags(&["arcade", "pink", "yellow"]),
        ..base(
            "arcade-glow",
            "Arcade Glow",
            Neon,
            "Bungee",
            400,
            0.06,
            "Arcade marquee: magenta glow, yellow spoken word.",
        )
    });

    // ───────────── Bold impact ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.1),
        display: Display::SingleWord,
        active: active(Some("#FFFFFF"), 1.0),
        animation: anim(Enter::Pop, WordMotion::None, 0.14),
        max_words: Some(1),
        tags: tags(&["one-word", "huge"]),
        ..base(
            "big-number",
            "Big Number",
            BoldImpact,
            "Archivo Black",
            400,
            0.11,
            "One huge word at a time.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: Fill::Duotone {
            a: c("#FFFFFF"),
            b: c(pl::SAFFRON),
        },
        stroke: stroke("#000000", 0.09),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.16),
        max_words: Some(4),
        tags: tags(&["duotone", "saffron"]),
        ..base(
            "duo-stack",
            "Duo Stack",
            BoldImpact,
            "Anton",
            400,
            0.08,
            "White and saffron words alternate.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.1),
        active: active(Some("#FFE14D"), 1.18),
        display: Display::Build,
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.3),
        max_words: Some(3),
        tags: tags(&["bounce", "build"]),
        ..base(
            "bounce-board",
            "Bounce Board",
            BoldImpact,
            "Luckiest Guy",
            400,
            0.075,
            "Comic caps bounce in word by word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: None,
        active: ActiveWord {
            color: Some(c("#000000")),
            scale: 1.0,
            plate: plate("#FFE14D", 0.18, 0.12, 0.06),
            underline: None,
        },
        shadow: shadow("#000000", 0.0, 0.06, 0.0),
        animation: anim(Enter::None, WordMotion::Pop, 0.12),
        max_words: Some(3),
        tags: tags(&["pill", "highlight", "podcast"]),
        ..base(
            "loudspeaker",
            "Loudspeaker",
            BoldImpact,
            "Montserrat",
            900,
            0.064,
            "Yellow box jumps to each spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#0A0A0A", 0.12),
        shadow: shadow("#E63946", 0.08, 0.08, 0.0),
        animation: anim(Enter::Zoom, WordMotion::None, 0.14),
        max_words: Some(3),
        tags: tags(&["thick", "red-shadow"]),
        ..base(
            "thunder-block",
            "Thunder Block",
            BoldImpact,
            "Bebas Neue",
            400,
            0.095,
            "Thick condensed caps with a red offset.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#111111"),
        line_plate: plate("#FFFFFF", 0.5, 0.4, 0.14),
        stroke: None,
        active: active(Some("#E63946"), 1.0),
        animation: anim(Enter::Pop, WordMotion::None, 0.16),
        max_words: Some(3),
        tags: tags(&["pill", "white-plate"]),
        ..base(
            "megaphone",
            "Megaphone",
            BoldImpact,
            "Poppins",
            900,
            0.058,
            "Black caps on a white pill, red spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FFFFFF", "#FFD6A5"], 90.0),
        stroke: stroke("#1D3557", 0.1),
        shadow: shadow("#1D3557", 0.0, 0.1, 0.0),
        animation: anim(Enter::SlideUp, WordMotion::Lift, 0.18),
        max_words: Some(3),
        tags: tags(&["poster", "navy"]),
        ..base(
            "poster-shout",
            "Poster Shout",
            BoldImpact,
            "Titan One",
            400,
            0.07,
            "Rounded poster caps with a navy block shadow.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.02,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.08),
        active: active(Some("#4ADE80"), 1.0),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.14),
        max_words: Some(3),
        tags: tags(&["sports", "condensed"]),
        ..base(
            "stadium",
            "Stadium",
            BoldImpact,
            "Big Shoulders Display",
            900,
            0.085,
            "Scoreboard condensed caps, turf-green spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFE14D"),
        stroke: stroke("#000000", 0.1),
        shadow: shadow("#000000", 0.06, 0.06, 0.0),
        active: active(Some("#FFFFFF"), 1.0),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.14),
        max_words: Some(3),
        tags: tags(&["yellow", "billboard"]),
        ..base(
            "billboard",
            "Billboard",
            BoldImpact,
            "Paytone One",
            400,
            0.07,
            "Billboard yellow with a hard black drop.",
        )
    });

    // ───────────── Indic-first ─────────────
    add(StyleSpec {
        fill: spectrum(&pl::HOLI, SpectrumBy::Word),
        stroke: stroke("#1B1B1B", 0.09),
        font: FontSpec {
            family: "Baloo 2".into(),
            weight: 800,
            italic: false,
            size: 0.07,
            fallback: vec![],
        },
        animation: anim(Enter::Pop, WordMotion::Pop, 0.16),
        max_words: Some(3),
        tags: tags(&["holi", "rainbow", "festival", "devanagari"]),
        ..base(
            "rangoli-pop",
            "Rangoli Pop",
            IndicFirst,
            "Baloo 2",
            800,
            0.07,
            "Festival colours word by word in rounded Baloo.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#5C3D00", 0.06),
        glow: glow(pl::HALDI, 0.2, 2),
        active: active(Some(pl::HALDI), 1.06),
        animation: anim(Enter::Fade, WordMotion::Pop, 0.2),
        tags: tags(&["turmeric", "warm", "glow"]),
        ..base(
            "haldi-glow",
            "Haldi Glow",
            IndicFirst,
            "Mukta",
            800,
            0.064,
            "Turmeric-gold glow, made for Devanagari.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::KHADI),
        line_plate: plate(pl::INDIGO, 0.16, 0.3, 0.12),
        stroke: None,
        active: active(Some(pl::HALDI), 1.0),
        tags: tags(&["indigo", "craft", "plate"]),
        ..base(
            "indigo-dye",
            "Indigo Dye",
            IndicFirst,
            "Hind",
            700,
            0.056,
            "Khadi-white on indigo cloth.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#E0F2FE", "#7DD3FC", "#0EA5E9"], 90.0),
        stroke: stroke("#0C2A3E", 0.07),
        animation: anim(Enter::SlideDown, WordMotion::None, 0.3),
        tags: tags(&["rain", "blue", "calm"]),
        ..base(
            "monsoon-ink",
            "Monsoon Ink",
            IndicFirst,
            "Tiro Devanagari Hindi",
            400,
            0.066,
            "Rain-blue gradient on a classic Devanagari serif.",
        )
    });
    add(StyleSpec {
        fill: solid("#111111"),
        line_plate: plate("#FFCC00", 0.14, 0.32, 0.12),
        stroke: None,
        active: active(Some("#0B6E4F"), 1.0),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.18),
        max_words: Some(4),
        tags: tags(&["yellow-black", "street"]),
        ..base(
            "auto-rickshaw",
            "Auto-Rickshaw",
            IndicFirst,
            "Baloo 2",
            800,
            0.062,
            "Rickshaw yellow-and-black with a green spoken word.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#FFF3B0", "#F7B32B", "#E4572E"], 90.0),
        stroke: stroke("#3D0C02", 0.09),
        shadow: shadow("#00000099", 0.05, 0.07, 0.0),
        animation: anim(Enter::Zoom, WordMotion::None, 0.4),
        tags: tags(&["bollywood", "title-card", "retro"]),
        ..base(
            "filmi-title",
            "Filmi Title",
            IndicFirst,
            "Rozha One",
            400,
            0.072,
            "Hand-painted film-title gradient.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#B91C1C", 0.04, 0.3, 0.14),
        stroke: None,
        active: active(Some("#FDE68A"), 1.0),
        tags: tags(&["roadside", "signboard"]),
        ..base(
            "dhaba-board",
            "Dhaba Board",
            IndicFirst,
            "Yatra One",
            400,
            0.064,
            "Roadside signboard: white on red.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        active: ActiveWord {
            underline: Some(c("#FFFFFF")),
            ..ActiveWord::default()
        },
        shadow: shadow("#00000099", 0.0, 0.03, 0.1),
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        tags: tags(&["tamil", "line", "minimal"]),
        ..base(
            "kolam-line",
            "Kolam Line",
            IndicFirst,
            "Anek Tamil",
            600,
            0.06,
            "Fine kolam-line underline; Anek covers Tamil.",
        )
    });
    add(StyleSpec {
        fill: solid("#1A1A1A"),
        line_plate: plate("#D9E4DD", 0.3, 0.3, 0.12),
        stroke: None,
        active: ActiveWord {
            color: Some(c("#FFFFFF")),
            plate: plate(pl::TERRACOTTA, 0.3, 0.1, 0.04),
            ..ActiveWord::default()
        },
        tags: tags(&["steel", "terracotta", "pill"]),
        ..base(
            "tiffin-box",
            "Tiffin Box",
            IndicFirst,
            "Anek Devanagari",
            700,
            0.058,
            "Steel-grey plate, terracotta pill on the spoken word.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::KHADI),
        stroke: stroke(pl::TERRACOTTA, 0.08),
        shadow: shadow("#4A1D0A", 0.05, 0.05, 0.0),
        tags: tags(&["earthy", "clay"]),
        ..base(
            "terracotta-tile",
            "Terracotta Tile",
            IndicFirst,
            "Laila",
            700,
            0.062,
            "Earthy clay outline on khadi white.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.08),
        active: active(Some(pl::SAFFRON), 1.0),
        animation: anim(Enter::None, WordMotion::Sweep, 0.2),
        tags: tags(&["sing-along", "music", "sweep"]),
        ..base(
            "lantern-sing",
            "Lantern Sing",
            IndicFirst,
            "Baloo 2",
            700,
            0.064,
            "Saffron fill sweeps through each word as it is sung.",
        )
    });
    add(StyleSpec {
        fill: Fill::Duotone {
            a: c("#FFFFFF"),
            b: c(pl::TEAL),
        },
        stroke: stroke("#06221F", 0.08),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        tags: tags(&["teal", "duotone", "dravidian"]),
        ..base(
            "backwater",
            "Backwater",
            IndicFirst,
            "Anek Malayalam",
            700,
            0.062,
            "White and backwater-teal words; Anek covers Malayalam.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke(pl::INK, 0.09),
        active: active(Some(pl::BLUSH), 1.1),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.3),
        tags: tags(&["telugu", "bounce"]),
        ..base(
            "pattu-silk",
            "Pattu Silk",
            IndicFirst,
            "Ramabhadra",
            400,
            0.066,
            "Bold Telugu-ready caps with a blush hop.",
        )
    });
    add(StyleSpec {
        fill: grad(&pl::SPECTRUM_COOL, 0.0),
        stroke: stroke("#0B0B2B", 0.08),
        animation: anim(Enter::PerChar, WordMotion::None, 0.2),
        tags: tags(&["bengali", "gradient", "per-char"]),
        ..base(
            "kantha-thread",
            "Kantha Thread",
            IndicFirst,
            "Galada",
            400,
            0.07,
            "Cool-spectrum thread colours, letters stitched in one by one.",
        )
    });
    more::extend(&mut v);
    world::extend(&mut v);
    v
}

/// Look up a preset by id.
pub fn get(id: &str) -> Option<StyleSpec> {
    all().into_iter().find(|s| s.id == id)
}

/// Search presets by name, group label, tag or description.
pub fn search(q: &str) -> Vec<StyleSpec> {
    let q = q.trim().to_lowercase();
    all()
        .into_iter()
        .filter(|s| {
            q.is_empty()
                || s.name.to_lowercase().contains(&q)
                || s.group.label().to_lowercase().contains(&q)
                || s.tags.iter().any(|t| t.contains(&q))
                || s.description.to_lowercase().contains(&q)
                || s.font.family.to_lowercase().contains(&q)
        })
        .collect()
}

/// Names we must never ship (observed on a competitor; CLEANROOM.md §2.1). Checked by a test.
pub const FORBIDDEN_NAMES: &[&str] = &[
    "lyrical pop",
    "center script",
    "script lessons",
    "hand wiggle",
    "hand underline",
    "red signature",
    "glow caps",
    "italic glow",
    "mint pop",
    "paper tags",
    "ekdam",
    "kinetic stack",
    "trio lockup",
    "neon script",
    "zyada",
    "magazine",
    "ink flow",
    "editorial",
    "viral minimalist",
    "script duo",
    "pop viral",
    "active box",
    "typo stairs",
    "word stairs",
    "word scatter",
    "slide glow by word",
    "letter slide",
    "punch line",
    "bounce up",
    "fade up",
    "fade down",
    "scale + fade",
    "blur in up",
    "blur in down",
    "color slide in",
    "color bounce up",
    "color bounce down",
    "characters",
    "characters snap",
    "type",
    "slide up words",
    "word fill",
    "bold pop",
    "flux glow",
    "shadow fade",
    "pill pop",
    "bold punch",
    "karaoke",
    "minimal",
    "neon night",
    "beast",
    "serif story",
    "typewriter",
    "outline",
    "gradient",
    "spotlight",
    "chip",
    "clean",
    "impact",
    "mrbeast",
    "hormozi",
    "read along",
    "tiktok",
];

/// Brand / product / creator words that must not appear anywhere in a preset's id, name, description or
/// tags, even as part of a longer name (CLEANROOM.md §2.1). Checked by a test.
pub const FORBIDDEN_TOKENS: &[&str] = &[
    "mrbeast",
    "mr beast",
    "hormozi",
    "tiktok",
    "capcut",
    "submagic",
    "veed",
    "opus clip",
    "descript",
    "captions.ai",
    "ekdam",
    "zyada",
    "instagram",
    "youtube",
    "netflix",
];

/// The pale-sample text used for gallery thumbnails.
pub const SAMPLE_WORDS: &[&str] = &["Every", "word", "lands", "on", "time"];

/// Contrast of a style's main fill against black and white footage (for the gallery's "works on" hint).
pub fn worst_contrast(s: &StyleSpec) -> f64 {
    let f = s.fill.primary();
    if s.line_plate.is_some() {
        return f.contrast(
            &s.line_plate
                .as_ref()
                .map(|p| p.color.with_alpha(255))
                .unwrap_or(Rgba::BLACK),
        );
    }
    let edge = s.stroke.as_ref().map(|st| st.color).unwrap_or(Rgba::BLACK);
    f.contrast(&edge)
}
