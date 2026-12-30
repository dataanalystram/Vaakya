//! Second wave of the built-in library (rainbow, sing-along, heritage, cinematic, podcast, news, plus more
//! Gen Z / minimal / neon / handwritten / Egyptian-inspired / Indic-first looks). Same clean-room rules as
//! the first wave: original names, original palettes, fonts only from the launch pack (fonts/manifest.json).

use super::palette as pl;
use super::{active, anim, base, glow, grad, plate, shadow, solid, spectrum, stroke, tags};
use crate::color::c;
use crate::spec::*;

pub(super) fn extend(v: &mut Vec<StyleSpec>) {
    use Group::*;
    let mut add = |s: StyleSpec| v.push(s);

    // ───────────── Rainbow & colour blends ─────────────
    add(StyleSpec {
        fill: spectrum(&pl::HOLI, SpectrumBy::Word),
        stroke: stroke("#1A1A1A", 0.08),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.18),
        max_words: Some(4),
        tags: tags(&["rainbow", "festival", "per-word"]),
        ..base(
            "holi-splash",
            "Holi Splash",
            Rainbow,
            "Lilita One",
            400,
            0.074,
            "Every word dipped in a different festival powder colour.",
        )
    });
    add(StyleSpec {
        fill: spectrum(
            &[
                "#FF6B5A", "#FFB238", "#E9F24A", "#3DE0F2", "#8E7CFF", "#C86BFA",
            ],
            SpectrumBy::Char,
        ),
        stroke: stroke("#16112B", 0.08),
        animation: anim(Enter::PerChar, WordMotion::None, 0.25),
        tags: tags(&["rainbow", "per-char", "playful"]),
        ..base(
            "prism-drift",
            "Prism Drift",
            Rainbow,
            "Fredoka",
            700,
            0.07,
            "Letter-by-letter prism hues that float in one at a time.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FF5F6D", "#FFC371"], 0.0),
        stroke: stroke("#2A0A12", 0.07),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        max_words: Some(4),
        tags: tags(&["gradient", "warm", "sunset"]),
        ..base(
            "dusk-ribbon",
            "Dusk Ribbon",
            Rainbow,
            "Poppins",
            800,
            0.064,
            "Coral-to-apricot blend across each line, bold caps.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#43E97B", "#38F9D7", "#5AA9FF"], 90.0),
        stroke: None,
        glow: glow("#38F9D7", 0.05, 1),
        shadow: shadow("#00000088", 0.0, 0.04, 0.08),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["gradient", "aurora", "cool"]),
        ..base(
            "aurora-veil",
            "Aurora Veil",
            Rainbow,
            "Outfit",
            800,
            0.066,
            "Green-to-sky aurora blend with a faint halo.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#FBC2EB", "#A6C1EE"], 0.0),
        stroke: stroke("#5B2A86", 0.09),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.3),
        max_words: Some(3),
        tags: tags(&["pastel", "gradient", "cute"]),
        ..base(
            "candy-floss",
            "Candy Floss",
            Rainbow,
            "Chewy",
            400,
            0.076,
            "Pastel pink-to-lilac blend with a plum outline.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#2BD2C3", "#3A7BFF", "#8E4BFF"], 0.0),
        stroke: stroke("#071A33", 0.08),
        active: active(Some(pl::GOLD), 1.06),
        animation: anim(Enter::Zoom, WordMotion::None, 0.25),
        tags: tags(&["gradient", "peacock", "devanagari"]),
        ..base(
            "peacock-sheen",
            "Peacock Sheen",
            Rainbow,
            "Baloo 2",
            800,
            0.066,
            "Teal-blue-violet plumage blend; Baloo also sets Devanagari.",
        )
    });
    add(StyleSpec {
        fill: spectrum(
            &[
                "#FF4D6D", "#FF9F1C", "#FFE14D", "#2EC4B6", "#4CC9F0", "#B5179E",
            ],
            SpectrumBy::Word,
        ),
        stroke: None,
        line_plate: plate("#111111D9", 0.25, 0.3, 0.12),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.2),
        max_words: Some(5),
        tags: tags(&["rainbow", "plate", "per-word"]),
        ..base(
            "colour-wheel",
            "Colour Wheel",
            Rainbow,
            "Bricolage Grotesque",
            800,
            0.06,
            "Six-hue word cycle on a dark rounded plate.",
        )
    });

    // ───────────── Bold sing-along highlight ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.07),
        active: ActiveWord {
            color: Some(c("#111111")),
            scale: 1.05,
            plate: plate(pl::HALDI, 0.35, 0.12, 0.05),
            ..ActiveWord::default()
        },
        animation: anim(Enter::Pop, WordMotion::Pop, 0.14),
        max_words: Some(3),
        tags: tags(&["word-highlight", "pill", "punchy"]),
        ..base(
            "stage-cue",
            "Stage Cue",
            SingAlong,
            "Montserrat",
            900,
            0.07,
            "Heavy caps; a turmeric pill jumps onto the word being said.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        upcoming: Some(c("#FFFFFF70")),
        stroke: stroke("#0A0A0A", 0.08),
        active: active(Some(pl::ACID), 1.15),
        animation: anim(Enter::None, WordMotion::Pop, 0.15),
        max_words: Some(3),
        tags: tags(&["word-highlight", "read-ahead", "music"]),
        ..base(
            "beat-drop",
            "Beat Drop",
            SingAlong,
            "Anton",
            400,
            0.088,
            "Upcoming words wait dimmed; the spoken one swells in lime.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#111111", 0.08),
        active: ActiveWord {
            color: Some(c("#FF3D7F")),
            underline: Some(c("#FF3D7F")),
            ..ActiveWord::default()
        },
        display: Display::Build,
        animation: anim(Enter::Pop, WordMotion::None, 0.12),
        max_words: Some(4),
        tags: tags(&["word-highlight", "build", "underline"]),
        ..base(
            "mic-check",
            "Mic Check",
            SingAlong,
            "Archivo Black",
            400,
            0.066,
            "Words stack up as spoken, the newest underlined in pink.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#06202A", 0.08),
        active: active(Some("#3DE0F2"), 1.0),
        animation: anim(Enter::None, WordMotion::Sweep, 0.2),
        tags: tags(&["sweep", "sing-along", "cyan"]),
        ..base(
            "echo-fill",
            "Echo Fill",
            SingAlong,
            "Lexend",
            800,
            0.066,
            "Cyan ink pours left to right through each word as it lands.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        upcoming: Some(c("#FFFFFF59")),
        stroke: None,
        shadow: shadow("#000000AA", 0.0, 0.05, 0.08),
        active: active(None, 1.1),
        animation: anim(Enter::Fade, WordMotion::Lift, 0.2),
        max_words: Some(4),
        tags: tags(&["word-highlight", "read-ahead", "wide"]),
        ..base(
            "chorus-line",
            "Chorus Line",
            SingAlong,
            "Unbounded",
            800,
            0.058,
            "Wide caps; the spoken word lifts out of a dimmed line.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.1),
        active: active(Some(pl::HALDI), 1.0),
        display: Display::SingleWord,
        animation: anim(Enter::Pop, WordMotion::None, 0.12),
        max_words: Some(1),
        tags: tags(&["single-word", "word-highlight", "huge"]),
        ..base(
            "hook-line",
            "Hook Line",
            SingAlong,
            "Paytone One",
            400,
            0.1,
            "One giant word at a time, haldi yellow on the beat.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#2B0E00", 0.08),
        active: active(Some(pl::SAFFRON), 1.0),
        animation: anim(Enter::None, WordMotion::Sweep, 0.2),
        tags: tags(&["sweep", "sing-along", "devanagari", "hindi"]),
        ..base(
            "antakshari",
            "Antakshari",
            SingAlong,
            "Anek Devanagari",
            800,
            0.064,
            "Saffron sing-along sweep built for Hindi lyrics.",
        )
    });

    // ───────────── Ancient & heritage ─────────────
    add(StyleSpec {
        fill: solid("#F3E3B5"),
        stroke: stroke("#4A2E14", 0.06),
        shadow: shadow("#2A170899", 0.03, 0.05, 0.04),
        animation: anim(Enter::Fade, WordMotion::None, 0.4),
        tags: tags(&["tamil", "palm-leaf", "manuscript"]),
        ..base(
            "palm-leaf",
            "Palm Leaf",
            Heritage,
            "Tiro Tamil",
            400,
            0.064,
            "Dried palm-leaf manuscript tone; Tiro covers Tamil.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.1,
        fill: grad(&["#FFFFFF", "#D9D4CC"], 90.0),
        stroke: stroke("#3A3A3A", 0.05),
        shadow: shadow("#00000066", 0.0, 0.04, 0.06),
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["roman", "marble", "carved"]),
        ..base(
            "roman-forum",
            "Roman Forum",
            Heritage,
            "Forum",
            400,
            0.06,
            "Spaced marble capitals, as if cut into a lintel.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::KHADI),
        stroke: stroke("#5A2D0C", 0.07),
        active: active(Some("#C99A2E"), 1.0),
        tags: tags(&["uncial", "monastic", "insular"]),
        ..base(
            "monastery-uncial",
            "Monastery Uncial",
            Heritage,
            "Uncial Antiqua",
            400,
            0.064,
            "Rounded insular letterforms; the spoken word gilded.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::GOLD),
        stroke: stroke("#3B1F0E", 0.08),
        shadow: shadow("#1A0D0599", 0.04, 0.05, 0.0),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.3),
        tags: tags(&["caravan", "gold", "storybook"]),
        ..base(
            "silk-road",
            "Silk Road",
            Heritage,
            "Almendra",
            700,
            0.066,
            "Caravan gold with a dark umber edge.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.05,
        fill: solid("#D8D2C4"),
        stroke: None,
        shadow: shadow("#1C1C1CCC", 0.04, 0.06, 0.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.4),
        tags: tags(&["carved", "stone", "decorative"]),
        ..base(
            "carved-stone",
            "Carved Stone",
            Heritage,
            "Cinzel Decorative",
            700,
            0.056,
            "Chiselled grey capitals with a deep cut shadow.",
        )
    });
    add(StyleSpec {
        fill: solid("#E6C79C"),
        stroke: stroke("#4A2E14", 0.08),
        shadow: shadow("#00000080", 0.03, 0.05, 0.02),
        tags: tags(&["sandstone", "devanagari", "edict"]),
        ..base(
            "sandstone-edict",
            "Sandstone Edict",
            Heritage,
            "Tiro Devanagari Hindi",
            400,
            0.066,
            "Weathered sandstone serif; Tiro sets Devanagari natively.",
        )
    });
    add(StyleSpec {
        fill: solid("#2A1E12"),
        stroke: None,
        line_plate: plate("#EFE3C8E6", 0.08, 0.3, 0.14),
        active: active(Some("#8B1E1E"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["vellum", "quill", "plate"]),
        ..base(
            "quill-vellum",
            "Quill & Vellum",
            Heritage,
            "IM Fell English",
            400,
            0.06,
            "Iron-gall ink on a vellum strip; the spoken word in rubric red.",
        )
    });

    // ───────────── Cinematic ─────────────
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.08,
        fill: solid("#F5F1E8"),
        stroke: None,
        shadow: shadow("#000000B3", 0.0, 0.03, 0.08),
        animation: Animation {
            enter: Enter::Fade,
            word: WordMotion::None,
            duration: 0.4,
            exit_fade: 0.3,
        },
        position: Position {
            y: 0.86,
            ..Position::default()
        },
        tags: tags(&["film", "letterbox", "subtle"]),
        ..base(
            "widescreen",
            "Widescreen",
            Cinematic,
            "Cormorant Garamond",
            600,
            0.05,
            "Spaced serif caps low in the frame, fading in and out.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.12,
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#00000099", 0.0, 0.02, 0.06),
        animation: Animation {
            enter: Enter::Fade,
            word: WordMotion::None,
            duration: 0.6,
            exit_fade: 0.4,
        },
        tags: tags(&["titles", "credits", "slow"]),
        ..base(
            "credits-roll",
            "Credits Roll",
            Cinematic,
            "Cinzel",
            500,
            0.046,
            "Wide-tracked title capitals with slow dissolves.",
        )
    });
    add(StyleSpec {
        font: FontSpec {
            family: "Crimson Pro".into(),
            weight: 400,
            italic: true,
            size: 0.06,
            fallback: vec![],
        },
        fill: solid("#E8E8E8"),
        stroke: None,
        shadow: shadow("#000000CC", 0.0, 0.03, 0.1),
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["noir", "italic", "moody"]),
        ..base(
            "noir-whisper",
            "Noir Whisper",
            Cinematic,
            "Crimson Pro",
            400,
            0.06,
            "Soft italic silver for moody, low-light scenes.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.06,
        fill: grad(&["#FFFFFF", "#B8B8B8"], 90.0),
        stroke: stroke("#0D0D0D", 0.05),
        shadow: shadow("#000000AA", 0.0, 0.05, 0.1),
        animation: anim(Enter::Zoom, WordMotion::None, 0.22),
        max_words: Some(3),
        tags: tags(&["trailer", "metallic", "impact"]),
        ..base(
            "trailer-slam",
            "Trailer Slam",
            Cinematic,
            "Bebas Neue",
            400,
            0.082,
            "Brushed-steel caps that zoom in like a trailer card.",
        )
    });
    add(StyleSpec {
        fill: solid("#F6D7A7"),
        stroke: None,
        shadow: shadow("#3D1E00B3", 0.0, 0.04, 0.1),
        glow: glow("#FFB46B", 0.06, 1),
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["warm", "serif", "vlog"]),
        ..base(
            "golden-hour",
            "Golden Hour",
            Cinematic,
            "Playfair Display",
            600,
            0.06,
            "Warm peach serif with a low-sun glow.",
        )
    });
    add(StyleSpec {
        case: Case::Lower,
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#00000099", 0.0, 0.02, 0.06),
        position: Position {
            y: 0.82,
            max_width: 0.7,
            ..Position::default()
        },
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["indie", "lowercase", "serif"]),
        ..base(
            "arthouse",
            "Arthouse",
            Cinematic,
            "Instrument Serif",
            400,
            0.062,
            "Lowercase narrow-measure serif for festival-cut films.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::GOLD),
        stroke: stroke("#2B1A00", 0.05),
        glow: glow("#E7B53C", 0.06, 2),
        animation: anim(Enter::Fade, WordMotion::None, 0.4),
        tags: tags(&["premiere", "art-deco", "gold"]),
        ..base(
            "opening-night",
            "Opening Night",
            Cinematic,
            "Limelight",
            400,
            0.064,
            "Art-deco marquee gold with a soft bulb glow.",
        )
    });

    // ───────────── Podcast & talk ─────────────
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#0F172AD9", 0.3, 0.3, 0.12),
        active: active(Some(pl::TEAL), 1.0),
        max_words: Some(6),
        tags: tags(&["podcast", "plate", "readable"]),
        ..base(
            "studio-talk",
            "Studio Talk",
            Podcast,
            "Inter",
            600,
            0.054,
            "Readable sans on a navy plate; teal marks the spoken word.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::KHADI),
        stroke: None,
        line_plate: plate("#2B1B12CC", 0.2, 0.3, 0.12),
        active: active(Some("#FFB46B"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        max_words: Some(6),
        tags: tags(&["podcast", "warm", "serif"]),
        ..base(
            "fireside",
            "Fireside",
            Podcast,
            "Lora",
            600,
            0.056,
            "Cream serif on a cocoa plate for long, warm conversations.",
        )
    });
    add(StyleSpec {
        fill: Fill::Duotone {
            a: c("#FFFFFF"),
            b: c(pl::BLUSH),
        },
        stroke: stroke("#1B1B1B", 0.07),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.18),
        max_words: Some(5),
        tags: tags(&["podcast", "duotone", "interview"]),
        ..base(
            "two-mics",
            "Two Mics",
            Podcast,
            "Manrope",
            700,
            0.058,
            "Alternating white and blush words, like two voices trading lines.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        upcoming: Some(c("#FFFFFF73")),
        stroke: stroke("#000000", 0.05),
        active: active(None, 1.04),
        max_words: Some(6),
        tags: tags(&["podcast", "read-ahead", "talk-show"]),
        ..base(
            "late-show-chat",
            "Late Show Chat",
            Podcast,
            "DM Sans",
            700,
            0.056,
            "Dimmed read-ahead so viewers follow fast talkers.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#08141A", 0.06),
        active: ActiveWord {
            underline: Some(c(pl::TEAL)),
            ..ActiveWord::default()
        },
        display: Display::Build,
        animation: anim(Enter::Fade, WordMotion::None, 0.12),
        max_words: Some(6),
        tags: tags(&["podcast", "build", "underline"]),
        ..base(
            "soundwave",
            "Soundwave",
            Podcast,
            "Space Grotesk",
            600,
            0.056,
            "Words appear as spoken, a teal bar riding under the newest.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#000000CC", 0.12, 0.3, 0.14),
        max_words: Some(7),
        tags: tags(&["accessible", "podcast", "high-contrast"]),
        ..base(
            "long-form",
            "Long-Form",
            Podcast,
            "Atkinson Hyperlegible",
            700,
            0.054,
            "High-legibility type on a near-black plate for full episodes.",
        )
    });

    // ───────────── News & bulletin ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#C1121F", 0.02, 0.3, 0.14),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.18),
        position: Position {
            y: 0.82,
            ..Position::default()
        },
        tags: tags(&["news", "urgent", "band"]),
        ..base(
            "breaking-band",
            "Breaking Band",
            News,
            "Roboto",
            800,
            0.052,
            "Square-cornered crimson band, white caps sliding in.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFC857"),
        stroke: None,
        line_plate: plate("#0B1F3A", 0.04, 0.3, 0.12),
        animation: anim(Enter::Typewriter, WordMotion::None, 0.2),
        tags: tags(&["news", "mono", "markets"]),
        ..base(
            "ticker-tape",
            "Ticker Tape",
            News,
            "IBM Plex Mono",
            600,
            0.05,
            "Amber monospace on a navy strip, typed out like a wire feed.",
        )
    });
    add(StyleSpec {
        fill: solid(pl::INK),
        stroke: None,
        line_plate: plate("#FFFFFFF2", 0.06, 0.3, 0.12),
        active: active(Some("#B91C1C"), 1.0),
        position: Position {
            y: 0.84,
            ..Position::default()
        },
        tags: tags(&["news", "serif", "anchor"]),
        ..base(
            "anchor-desk",
            "Anchor Desk",
            News,
            "Source Serif 4",
            600,
            0.052,
            "Ink serif on a white lower strip; red marks the spoken word.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#1F2937E6", 0.08, 0.3, 0.12),
        active: ActiveWord {
            underline: Some(c("#FACC15")),
            ..ActiveWord::default()
        },
        tags: tags(&["news", "reporter", "outdoor"]),
        ..base(
            "field-report",
            "Field Report",
            News,
            "Work Sans",
            700,
            0.054,
            "Slate strip with a yellow cue bar for on-location pieces.",
        )
    });
    add(StyleSpec {
        fill: solid("#1E1E1E"),
        stroke: None,
        line_plate: plate("#F4EDE0F2", 0.04, 0.3, 0.12),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["news", "print", "serif"]),
        ..base(
            "morning-bulletin",
            "Morning Bulletin",
            News,
            "Libre Caslon Text",
            700,
            0.052,
            "Newsprint serif on an off-white strip.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#7F1D1D", 0.04, 0.3, 0.14),
        active: active(Some("#FDE68A"), 1.0),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.18),
        tags: tags(&["news", "hindi", "devanagari"]),
        ..base(
            "samachar",
            "Samachar",
            News,
            "Mukta",
            700,
            0.056,
            "Maroon bulletin strip made for Hindi headlines.",
        )
    });

    // ───────────── Gen Z (more) ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.12),
        active: active(Some("#FF6B5A"), 1.12),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.14),
        max_words: Some(2),
        tags: tags(&["chunky", "word-highlight", "reels"]),
        ..base(
            "no-cap",
            "No Cap",
            GenZ,
            "Dela Gothic One",
            400,
            0.074,
            "Chunky square caps, coral pop on the spoken word.",
        )
    });
    add(StyleSpec {
        fill: spectrum(&pl::SPECTRUM_WARM, SpectrumBy::Word),
        stroke: stroke("#2A1A00", 0.07),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.28),
        max_words: Some(3),
        tags: tags(&["bubbly", "per-word", "fun"]),
        ..base(
            "bubble-wrap",
            "Bubble Wrap",
            GenZ,
            "Rubik Bubbles",
            400,
            0.072,
            "Puffy letters in warm hues that boing in.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#F5F5F5", "#9E9E9E", "#FFFFFF"], 90.0),
        stroke: stroke("#2D2D7A", 0.07),
        glow: glow("#9DB4FF", 0.05, 1),
        animation: anim(Enter::Zoom, WordMotion::None, 0.2),
        max_words: Some(3),
        tags: tags(&["y2k", "chrome", "metallic"]),
        ..base(
            "chrome-2002",
            "Chrome 2002",
            GenZ,
            "Syne",
            800,
            0.068,
            "Millennium chrome blend with a periwinkle rim.",
        )
    });

    // ───────────── Minimal (more) ─────────────
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#00000073", 0.0, 0.02, 0.05),
        tags: tags(&["thin", "quiet", "sans"]),
        ..base(
            "paper-thin",
            "Paper Thin",
            Minimal,
            "Geist",
            400,
            0.054,
            "Light sans with only a breath of shadow.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        line_plate: plate("#00000066", 0.1, 0.24, 0.1),
        tags: tags(&["plate", "quiet", "sans"]),
        ..base(
            "calm-caption",
            "Calm Caption",
            Minimal,
            "Figtree",
            600,
            0.052,
            "Small sans on a faint translucent strip.",
        )
    });

    // ───────────── Neon (more) ─────────────
    add(StyleSpec {
        fill: solid("#FFF5D6"),
        stroke: None,
        glow: glow("#FFB238", 0.08, 3),
        animation: anim(Enter::Fade, WordMotion::None, 0.25),
        tags: tags(&["neon", "festival", "warm"]),
        ..base(
            "diya-wire",
            "Diya Wire",
            Neon,
            "Righteous",
            400,
            0.066,
            "Warm string-light glow, like lamps along a balcony.",
        )
    });
    add(StyleSpec {
        fill: solid("#E6FFFB"),
        stroke: None,
        glow: glow("#00F5D4", 0.07, 2),
        active: active(Some("#FF3DF2"), 1.06),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.18),
        tags: tags(&["neon", "laser", "word-highlight"]),
        ..base(
            "laser-lane",
            "Laser Lane",
            Neon,
            "Tilt Warp",
            400,
            0.066,
            "Mint laser glow; the spoken word flips to magenta.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FDE2FF"),
        stroke: None,
        glow: glow(pl::ULTRAVIOLET, 0.08, 3),
        animation: anim(Enter::Fade, WordMotion::None, 0.2),
        tags: tags(&["neon", "night", "condensed"]),
        ..base(
            "midnight-metro",
            "Midnight Metro",
            Neon,
            "Big Shoulders Display",
            800,
            0.072,
            "Tall condensed caps humming with violet tube light.",
        )
    });

    // ───────────── Handwritten (more) ─────────────
    add(StyleSpec {
        fill: solid("#1F1F1F"),
        stroke: None,
        line_plate: plate("#FFE66D", 0.06, 0.28, 0.12),
        position: Position {
            rotate: -2.0,
            ..Position::default()
        },
        animation: anim(Enter::Pop, WordMotion::None, 0.2),
        max_words: Some(5),
        tags: tags(&["handwritten", "sticky", "tilt"]),
        ..base(
            "sticky-note",
            "Sticky Note",
            Handwritten,
            "Patrick Hand",
            400,
            0.064,
            "Felt-tip words on a slightly crooked yellow note.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: None,
        shadow: shadow("#000000A6", 0.02, 0.04, 0.06),
        animation: anim(Enter::Typewriter, WordMotion::None, 0.25),
        tags: tags(&["handwritten", "journal", "soft"]),
        ..base(
            "sunday-journal",
            "Sunday Journal",
            Handwritten,
            "Caveat",
            700,
            0.072,
            "Loose journal handwriting that writes itself out.",
        )
    });
    add(StyleSpec {
        fill: spectrum(&pl::SPECTRUM_WARM, SpectrumBy::Word),
        stroke: stroke("#1A1A1A", 0.08),
        animation: anim(Enter::Pop, WordMotion::Bounce, 0.25),
        max_words: Some(4),
        tags: tags(&["handwritten", "kids", "crayon"]),
        ..base(
            "crayon-scrawl",
            "Crayon Scrawl",
            Handwritten,
            "Gochi Hand",
            400,
            0.072,
            "Kid-scrawl lettering in a box of warm crayons.",
        )
    });

    // ───────────── Egyptian-inspired display (more) ─────────────
    add(StyleSpec {
        case: Case::Upper,
        letter_spacing: 0.06,
        fill: solid(pl::INK),
        stroke: None,
        line_plate: plate(pl::GOLD, 0.6, 0.4, 0.12),
        tags: tags(&["cartouche", "gold", "pill"]),
        ..base(
            "cartouche",
            "Cartouche",
            Egyptian,
            "Marcellus SC",
            400,
            0.056,
            "Ink capitals inside a rounded gold cartouche.",
        )
    });
    add(StyleSpec {
        fill: solid("#F2C14E"),
        stroke: stroke("#5B3A1A", 0.09),
        shadow: shadow("#2B1A0ACC", 0.05, 0.06, 0.0),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        tags: tags(&["slab", "desert", "warm"]),
        ..base(
            "desert-slab",
            "Desert Slab",
            Egyptian,
            "Rokkitt",
            800,
            0.068,
            "Heavy slab serif in dune gold with a burnt edge.",
        )
    });
    add(StyleSpec {
        fill: solid("#3FB8C9"),
        stroke: stroke("#0C2A40", 0.08),
        glow: glow(pl::GOLD, 0.05, 1),
        tags: tags(&["faience", "turquoise", "slab"]),
        ..base(
            "faience-blue",
            "Faience Blue",
            Egyptian,
            "Josefin Slab",
            700,
            0.066,
            "Glazed-turquoise slab letters with a gold halo.",
        )
    });

    // ───────────── Indic-first (more) ─────────────
    add(StyleSpec {
        fill: solid("#6B2E12"),
        stroke: None,
        line_plate: plate("#F7E1C1F2", 0.3, 0.3, 0.12),
        active: active(Some("#B4451F"), 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["devanagari", "handwritten", "henna"]),
        ..base(
            "mehndi-swirl",
            "Mehndi Swirl",
            IndicFirst,
            "Kalam",
            700,
            0.066,
            "Henna-brown handwriting on a sandal plate; Kalam writes Devanagari.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#3B0A0A", 0.08),
        active: ActiveWord {
            color: Some(c("#1A1A1A")),
            plate: plate("#FFD23F", 0.3, 0.1, 0.04),
            ..ActiveWord::default()
        },
        animation: anim(Enter::Pop, WordMotion::None, 0.16),
        tags: tags(&["tamil", "festival", "pill"]),
        ..base(
            "thiruvizha",
            "Thiruvizha",
            IndicFirst,
            "Hind Madurai",
            700,
            0.062,
            "Temple-festival marigold pill on the spoken word; Tamil-ready.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#B91C1C", 0.08),
        active: active(Some("#FDE68A"), 1.06),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        tags: tags(&["bengali", "floor-art", "red-white"]),
        ..base(
            "alpana",
            "Alpana",
            IndicFirst,
            "Hind Siliguri",
            700,
            0.062,
            "Red-and-white floor-art palette; Hind Siliguri sets Bengali.",
        )
    });
    add(StyleSpec {
        fill: spectrum(&pl::HOLI, SpectrumBy::Word),
        stroke: stroke("#1A0B2E", 0.08),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.28),
        max_words: Some(4),
        tags: tags(&["gujarati", "dance", "per-word"]),
        ..base(
            "garba-night",
            "Garba Night",
            IndicFirst,
            "Baloo Bhai 2",
            800,
            0.066,
            "Twirling festival colours per word; Baloo Bhai sets Gujarati.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#0B3D2E", 0.09),
        active: active(Some(pl::HALDI), 1.14),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.15),
        max_words: Some(3),
        tags: tags(&["gurmukhi", "punjabi", "dhol"]),
        ..base(
            "dhol-beat",
            "Dhol Beat",
            IndicFirst,
            "Baloo Paaji 2",
            800,
            0.068,
            "Punchy pop on every beat; Baloo Paaji sets Gurmukhi.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#FFE08A", "#E7B53C", "#B8860B"], 90.0),
        stroke: stroke("#5A0F1C", 0.08),
        animation: anim(Enter::Fade, WordMotion::None, 0.3),
        tags: tags(&["kannada", "silk", "gold"]),
        ..base(
            "mysuru-silk",
            "Mysuru Silk",
            IndicFirst,
            "Baloo Tamma 2",
            700,
            0.064,
            "Gold zari blend with a maroon border; Baloo Tamma sets Kannada.",
        )
    });
    add(StyleSpec {
        fill: solid("#2BB673"),
        stroke: stroke("#FFF3B0", 0.07),
        shadow: shadow("#000000AA", 0.03, 0.05, 0.0),
        active: active(Some("#E63946"), 1.06),
        tags: tags(&["malayalam", "theatre", "green"]),
        ..base(
            "kathakali",
            "Kathakali",
            IndicFirst,
            "Baloo Chettan 2",
            800,
            0.064,
            "Dance-drama green and cream, red on the spoken word; Malayalam-ready.",
        )
    });
}
