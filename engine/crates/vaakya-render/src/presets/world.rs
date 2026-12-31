//! Third wave (Ram, 30 Dec 2026: "anime styles, funny styles, kids, foreign styles, premium ones"):
//! anime & manga, funny & meme, kids & cartoon, world styles and premium looks. Same clean-room rules:
//! original names and palettes, no show/brand/creator names, fonts only from the launch pack.

use super::{active, anim, base, glow, grad, plate, shadow, solid, spectrum, stroke, tags};
use crate::spec::*;

fn hl(color: &str, scale: f32) -> ActiveWord {
    active(Some(color), scale)
}

fn chip(text: Option<&str>, bg: &str) -> ActiveWord {
    ActiveWord {
        color: text.map(crate::color::c),
        scale: 1.06,
        plate: plate(bg, 0.25, 0.18, 0.06),
        ..ActiveWord::default()
    }
}

pub(super) fn extend(v: &mut Vec<StyleSpec>) {
    use Group::*;
    let mut add = |s: StyleSpec| v.push(s);

    // ───────────── Anime & manga ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#111111", 0.16),
        active: hl("#FFE14D", 1.18),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.14),
        max_words: Some(3),
        tags: tags(&["anime", "manga", "action", "shout"]),
        ..base(
            "shonen-shout",
            "Shonen Shout",
            Anime,
            "Bangers",
            400,
            0.09,
            "Thick-inked action lettering that punches on every word.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#FFB3D9", "#B9A7FF"], 90.0),
        stroke: stroke("#5A2A6E", 0.09),
        glow: glow("#FFD1EC", 0.05, 1),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.22),
        tags: tags(&["anime", "kawaii", "pastel", "cute"]),
        ..base(
            "kawaii-pop",
            "Kawaii Pop",
            Anime,
            "Fredoka",
            700,
            0.072,
            "Pastel pink-to-lilac letters that bounce in, soft and cute.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#111111"),
        line_plate: plate("#FFFFFF", 0.08, 0.3, 0.14),
        stroke: stroke("#111111", 0.02),
        active: hl("#D7263D", 1.08),
        animation: anim(Enter::Zoom, WordMotion::None, 0.16),
        max_words: Some(4),
        tags: tags(&["manga", "speech bubble", "panel", "comic"]),
        ..base(
            "manga-panel",
            "Manga Panel",
            Anime,
            "Dela Gothic One",
            400,
            0.06,
            "Black ink on a white speech-panel card, red on the active word.",
        )
    });
    add(StyleSpec {
        fill: solid("#E9FBFF"),
        glow: glow("#3BC7FF", 0.08, 2),
        stroke: stroke("#0A2A4A", 0.05),
        active: hl("#7DF9FF", 1.1),
        animation: anim(Enter::Fade, WordMotion::Lift, 0.25),
        tags: tags(&["anime", "magic", "spell", "glow"]),
        ..base(
            "spirit-spell",
            "Spirit Spell",
            Anime,
            "Cinzel",
            700,
            0.064,
            "Icy glowing letters that rise as each word is spoken, like a casting chant.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FF6A00", "#FFD000"], 90.0),
        stroke: stroke("#2B0A00", 0.12),
        shadow: shadow("#00000099", 0.0, 0.05, 0.02),
        active: hl("#FFFFFF", 1.2),
        animation: anim(Enter::Zoom, WordMotion::Pop, 0.12),
        max_words: Some(2),
        tags: tags(&["anime", "power up", "fire", "battle"]),
        ..base(
            "power-surge",
            "Power Surge",
            Anime,
            "Russo One",
            400,
            0.088,
            "Fire-gradient battle cry, two words at a time, zooming in hard.",
        )
    });
    add(StyleSpec {
        fill: solid("#2B2B2B"),
        line_plate: plate("#FFF6E0", 0.4, 0.28, 0.12),
        active: chip(Some("#FFFFFF"), "#FF7AA8"),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.2),
        tags: tags(&["anime", "slice of life", "soft", "subtitle"]),
        ..base(
            "slice-of-life",
            "Slice of Life",
            Anime,
            "Kalam",
            700,
            0.058,
            "Gentle handwritten subtitles on a cream card with a pink word chip.",
        )
    });

    // ───────────── Funny & meme ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.14),
        animation: anim(Enter::None, WordMotion::None, 0.1),
        tags: tags(&["meme", "funny", "classic", "impact"]),
        ..base(
            "meme-classic",
            "Meme Classic",
            Funny,
            "Anton",
            400,
            0.085,
            "White block caps with a heavy black outline: the classic meme look.",
        )
    });
    add(StyleSpec {
        fill: spectrum(
            &["#FF3B3B", "#FFC93C", "#3BFF8F", "#3BC8FF", "#C23BFF"],
            SpectrumBy::Char,
        ),
        stroke: stroke("#111111", 0.1),
        animation: anim(Enter::PerChar, WordMotion::Bounce, 0.2),
        max_words: Some(3),
        tags: tags(&["funny", "silly", "rainbow", "wobble"]),
        ..base(
            "goofball",
            "Goofball",
            Funny,
            "Chewy",
            400,
            0.08,
            "Every letter a different colour, bouncing like it can't sit still.",
        )
    });
    add(StyleSpec {
        fill: solid("#111111"),
        line_plate: plate("#FFE600", 0.1, 0.24, 0.1),
        active: hl("#E4002B", 1.12),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.12),
        max_words: Some(4),
        tags: tags(&["funny", "reaction", "punchline", "highlight"]),
        ..base(
            "punchline",
            "Punchline",
            Funny,
            "Archivo Black",
            400,
            0.064,
            "Yellow sticker strip, the punchline word goes red and big.",
        )
    });
    add(StyleSpec {
        fill: solid("#F5F5F5"),
        line_plate: plate("#000000CC", 0.0, 0.2, 0.08),
        animation: anim(Enter::Typewriter, WordMotion::None, 0.35),
        tags: tags(&["funny", "awkward", "deadpan", "typewriter"]),
        ..base(
            "awkward-silence",
            "Awkward Silence",
            Funny,
            "Space Mono",
            400,
            0.05,
            "Deadpan mono text that types itself out on a black bar.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FF00C8", "#00F0FF"], 0.0),
        stroke: stroke("#140022", 0.1),
        glow: glow("#FF00C8", 0.06, 1),
        active: hl("#FFFFFF", 1.25),
        animation: anim(Enter::Zoom, WordMotion::Pop, 0.1),
        max_words: Some(2),
        tags: tags(&["funny", "hype", "loud", "glitch"]),
        ..base(
            "big-reaction",
            "Big Reaction",
            Funny,
            "Rubik Glitch",
            400,
            0.09,
            "Loud glitchy pink-to-cyan caps for over-the-top reactions.",
        )
    });
    add(StyleSpec {
        fill: solid("#3A2A1A"),
        line_plate: plate("#F2E6C9", 0.15, 0.26, 0.12),
        stroke: None,
        active: hl("#C0392B", 1.05),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.2),
        tags: tags(&["funny", "silent film", "retro", "intertitle"]),
        ..base(
            "silent-film-gag",
            "Silent Film Gag",
            Funny,
            "Rye",
            400,
            0.056,
            "Old-time intertitle card for slapstick moments.",
        )
    });

    // ───────────── Kids & cartoon ─────────────
    add(StyleSpec {
        fill: spectrum(
            &["#FF5E5B", "#FFB400", "#3CBF4F", "#2E86FF", "#9B5DE5"],
            SpectrumBy::Word,
        ),
        stroke: stroke("#FFFFFF", 0.12),
        shadow: shadow("#00000055", 0.0, 0.04, 0.03),
        animation: anim(Enter::Bounce, WordMotion::Bounce, 0.25),
        max_words: Some(4),
        tags: tags(&["kids", "crayon", "colourful", "playful"]),
        ..base(
            "crayon-box",
            "Crayon Box",
            Kids,
            "Baloo 2",
            800,
            0.074,
            "Each word a new crayon colour with a chunky white outline.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#1E5AA8", 0.14),
        active: hl("#FFD23F", 1.15),
        animation: anim(Enter::Pop, WordMotion::Bounce, 0.2),
        tags: tags(&["kids", "cartoon", "bubbly", "story"]),
        ..base(
            "bubble-buddies",
            "Bubble Buddies",
            Kids,
            "Rubik Bubbles",
            400,
            0.078,
            "Puffy bubble letters, the word being read turns sunshine yellow.",
        )
    });
    add(StyleSpec {
        fill: solid("#2D2D2D"),
        line_plate: plate("#FFFFFF", 0.5, 0.3, 0.14),
        active: chip(Some("#FFFFFF"), "#34C759"),
        animation: anim(Enter::SlideUp, WordMotion::Sweep, 0.2),
        tags: tags(&["kids", "read along", "learning", "phonics"]),
        ..base(
            "storybook-trail",
            "Storybook Trail",
            Kids,
            "Atkinson Hyperlegible",
            700,
            0.064,
            "Big, easy-to-read words; a green chip follows along for early readers.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#FFE45E", "#FF9F1C"], 90.0),
        stroke: stroke("#5B2C00", 0.12),
        animation: anim(Enter::Bounce, WordMotion::Pop, 0.22),
        max_words: Some(3),
        tags: tags(&["kids", "cartoon", "sunny", "fun"]),
        ..base(
            "sunny-toon",
            "Sunny Toon",
            Kids,
            "Titan One",
            400,
            0.08,
            "Sunny yellow-orange cartoon lettering that pops on each word.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#7B2CBF", 0.12),
        glow: glow("#E0AAFF", 0.06, 1),
        active: hl("#FFC8DD", 1.1),
        animation: anim(Enter::Fade, WordMotion::Lift, 0.3),
        tags: tags(&["kids", "bedtime", "fairy tale", "dreamy"]),
        ..base(
            "bedtime-story",
            "Bedtime Story",
            Kids,
            "Patrick Hand",
            400,
            0.066,
            "Dreamy purple-outlined letters for bedtime stories and lullabies.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#00B4D8"),
        stroke: stroke("#FFFFFF", 0.14),
        shadow: shadow("#03045E88", 0.03, 0.05, 0.0),
        active: hl("#FF4D6D", 1.15),
        animation: anim(Enter::Zoom, WordMotion::Bounce, 0.18),
        max_words: Some(3),
        tags: tags(&["kids", "gaming", "toy", "blocky"]),
        ..base(
            "toy-blocks",
            "Toy Blocks",
            Kids,
            "Luckiest Guy",
            400,
            0.08,
            "Chunky toy-block letters with a pop of red on the active word.",
        )
    });

    // ───────────── World styles ─────────────
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.06),
        active: hl("#FFE600", 1.0),
        animation: anim(Enter::Fade, WordMotion::None, 0.15),
        tags: tags(&["korean", "variety show", "k-style", "bright"]),
        ..base(
            "seoul-variety",
            "Seoul Variety",
            World,
            "Lilita One",
            400,
            0.066,
            "Bright variety-show captions with a yellow highlight, Korean TV style.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#D7263D", 0.08),
        shadow: shadow("#00000088", 0.0, 0.03, 0.02),
        active: hl("#FFD6E0", 1.05),
        animation: anim(Enter::Pop, WordMotion::None, 0.14),
        tags: tags(&["japanese", "tokyo", "telop", "tv"]),
        ..base(
            "tokyo-telop",
            "Tokyo Telop",
            World,
            "Bungee",
            400,
            0.064,
            "Japanese TV telop: white letters with a red rim, quick pops.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#F7D774", "#C99A2E"], 90.0),
        stroke: stroke("#3A2200", 0.06),
        glow: glow("#F7D774", 0.04, 1),
        animation: anim(Enter::Fade, WordMotion::None, 0.35),
        tags: tags(&["arabic", "middle east", "gold", "elegant"]),
        ..base(
            "desert-gold",
            "Desert Gold",
            World,
            "Noto Naskh Arabic",
            700,
            0.064,
            "Polished gold lettering in a Naskh feel, elegant for Gulf audiences.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#00A859", "#FFD100", "#E4002B"], 0.0),
        stroke: stroke("#111111", 0.08),
        animation: anim(Enter::SlideUp, WordMotion::Bounce, 0.18),
        max_words: Some(3),
        tags: tags(&["latin", "fiesta", "carnival", "festive"]),
        ..base(
            "fiesta",
            "Fiesta",
            World,
            "Paytone One",
            400,
            0.074,
            "Carnival colours across each line, bouncy and loud.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#0B3D91", 0.1, 0.22, 0.08),
        active: hl("#FFCC00", 1.0),
        animation: anim(Enter::SlideLeft, WordMotion::None, 0.2),
        tags: tags(&["european", "euro", "broadcast", "clean"]),
        ..base(
            "euro-broadcast",
            "Euro Broadcast",
            World,
            "Work Sans",
            700,
            0.054,
            "Clean European broadcast lower-third in navy and gold.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#B8860B", 0.08),
        glow: glow("#FFD700", 0.07, 2),
        active: hl("#FF4F9A", 1.12),
        animation: anim(Enter::Zoom, WordMotion::Pop, 0.2),
        max_words: Some(3),
        tags: tags(&["bollywood", "filmi", "masala", "dramatic"]),
        ..base(
            "filmi-dhamaka",
            "Filmi Dhamaka",
            World,
            "Rozha One",
            400,
            0.078,
            "Golden-glow filmi drama lettering, every line a blockbuster.",
        )
    });

    // ───────────── Premium ─────────────
    add(StyleSpec {
        fill: grad(&["#FFFFFF", "#D8D8D8"], 90.0),
        shadow: shadow("#00000099", 0.0, 0.03, 0.1),
        active: hl("#E8C46A", 1.0),
        letter_spacing: 0.04,
        animation: anim(Enter::Fade, WordMotion::Sweep, 0.4),
        tags: tags(&["premium", "luxury", "elegant", "brand"]),
        ..base(
            "velvet-gold",
            "Velvet Gold",
            Premium,
            "Playfair Display",
            700,
            0.06,
            "Silver serif with a slow gold sweep through each word: luxury-brand feel.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        letter_spacing: 0.18,
        shadow: shadow("#00000088", 0.0, 0.02, 0.08),
        animation: anim(Enter::Fade, WordMotion::None, 0.5),
        tags: tags(&["premium", "fashion", "minimal", "tracked"]),
        ..base(
            "runway",
            "Runway",
            Premium,
            "Syne",
            600,
            0.046,
            "Wide-tracked fashion caps that fade in like a runway title.",
        )
    });
    add(StyleSpec {
        fill: solid("#F4F4F4"),
        line_plate: plate("#FFFFFF1F", 0.35, 0.3, 0.14),
        stroke: None,
        active: chip(Some("#111111"), "#FFFFFF"),
        animation: anim(Enter::SlideUp, WordMotion::None, 0.25),
        tags: tags(&["premium", "glass", "frosted", "modern"]),
        ..base(
            "frosted-glass",
            "Frosted Glass",
            Premium,
            "Geist",
            600,
            0.056,
            "Frosted-glass card, the active word flips to a white chip.",
        )
    });
    add(StyleSpec {
        fill: grad(&["#C0C0C0", "#FFFFFF", "#9E9E9E"], 90.0),
        stroke: stroke("#1A1A1A", 0.04),
        glow: glow("#FFFFFF", 0.03, 1),
        animation: anim(Enter::Zoom, WordMotion::Lift, 0.3),
        tags: tags(&["premium", "chrome", "metal", "y2k"]),
        ..base(
            "liquid-chrome",
            "Liquid Chrome",
            Premium,
            "Unbounded",
            800,
            0.062,
            "Polished chrome letters that lift gently on each word.",
        )
    });
    add(StyleSpec {
        fill: solid("#EDE6D6"),
        active: hl("#C9A227", 1.0),
        letter_spacing: 0.02,
        shadow: shadow("#00000077", 0.0, 0.02, 0.06),
        animation: anim(Enter::Fade, WordMotion::Sweep, 0.45),
        tags: tags(&["premium", "documentary", "serif", "film"]),
        ..base(
            "noir-serif",
            "Noir Serif",
            Premium,
            "Cormorant Garamond",
            600,
            0.064,
            "Ivory film-serif with a quiet gold sweep for documentaries.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#8E2DE2", "#4A00E0"], 0.0),
        stroke: stroke("#FFFFFF", 0.05),
        glow: glow("#8E2DE2", 0.06, 1),
        active: hl("#FFFFFF", 1.1),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.16),
        max_words: Some(3),
        tags: tags(&["premium", "creator", "violet", "bold"]),
        ..base(
            "royal-violet",
            "Royal Violet",
            Premium,
            "Montserrat",
            800,
            0.07,
            "Rich violet gradient with a white rim, a premium creator look.",
        )
    });

    // ───────────── 2026 creator favourites (original takes on the most-used looks) ─────────────
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.12),
        active: hl("#FFD114", 1.08),
        animation: anim(Enter::Pop, WordMotion::Pop, 0.2),
        max_words: Some(3),
        tags: tags(&["trending", "bold", "gold", "highlight", "reels"]),
        ..base(
            "golden-hook",
            "Golden Hook",
            BoldImpact,
            "Montserrat",
            900,
            0.068,
            "Heavy white caps, the spoken word turns gold and pops: the most-used Reels look.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        active: chip(Some("#FFFFFF"), "#DB332E"),
        animation: anim(Enter::Fade, WordMotion::None, 0.2),
        max_words: Some(3),
        tags: tags(&["trending", "pill", "chip", "highlight"]),
        ..base(
            "pill-chase",
            "Pill Chase",
            BoldImpact,
            "Archivo Black",
            400,
            0.062,
            "A red pill jumps from word to word as you speak.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        display: Display::SingleWord,
        fill: solid("#FFFFFF"),
        stroke: stroke("#000000", 0.08),
        active: hl("#C6FF33", 1.0),
        animation: anim(Enter::Zoom, WordMotion::None, 0.22),
        tags: tags(&["trending", "one word", "giant", "stomp"]),
        ..base(
            "mega-word",
            "Mega Word",
            BoldImpact,
            "Anton",
            400,
            0.15,
            "One giant word at a time, stomping in from big to normal.",
        )
    });
    add(StyleSpec {
        case: Case::Lower,
        fill: solid("#FFFFFF"),
        upcoming: Some(crate::color::c("#FFFFFF80")),
        shadow: shadow("#00000099", 0.0, 0.02, 0.06),
        animation: anim(Enter::Fade, WordMotion::None, 0.15),
        max_words: Some(4),
        tags: tags(&["trending", "lowercase", "quiet", "minimal"]),
        ..base(
            "quiet-lower",
            "Quiet Lower",
            Minimal,
            "Poppins",
            600,
            0.056,
            "Soft lowercase; words not yet spoken wait at half strength.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: grad(&["#FFD84D", "#FB8B24", "#F25C05"], 0.0),
        stroke: stroke("#1A0A00", 0.06),
        glow: glow("#FB8B24", 0.05, 1),
        animation: anim(Enter::SlideUp, WordMotion::Shine, 0.3),
        max_words: Some(3),
        tags: tags(&["trending", "shine", "gradient", "premium"]),
        ..base(
            "shine-line",
            "Shine Line",
            Premium,
            "Montserrat",
            900,
            0.07,
            "Sunset gradient with a light sweep gliding over every spoken word.",
        )
    });
    add(StyleSpec {
        case: Case::Upper,
        fill: solid("#FFFFFF"),
        stroke: stroke("#111111", 0.1),
        active: hl("#4CFF5B", 1.15),
        animation: anim(Enter::Stairs, WordMotion::None, 0.24),
        max_words: Some(4),
        tags: tags(&["trending", "stairs", "stagger", "kinetic"]),
        ..base(
            "stair-step",
            "Stair Step",
            GenZ,
            "Bebas Neue",
            400,
            0.08,
            "Words climb in one step at a time; the power word glows green.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        stroke: stroke("#2B0A3D", 0.1),
        active: hl("#FF4FD8", 1.1),
        animation: anim(Enter::Scatter, WordMotion::Pop, 0.32),
        max_words: Some(4),
        tags: tags(&["trending", "scatter", "kinetic", "playful"]),
        ..base(
            "scatter-pop",
            "Scatter Pop",
            GenZ,
            "Poppins",
            800,
            0.066,
            "Words fly in from every direction and snap into the line.",
        )
    });
    add(StyleSpec {
        fill: solid("#FFFFFF"),
        line_plate: plate("#0B0B12B0", 0.3, 0.3, 0.14),
        active: hl("#8AFFC1", 1.0),
        animation: anim(Enter::Fade, WordMotion::Shine, 0.2),
        max_words: Some(6),
        tags: tags(&["trending", "podcast", "box", "shine"]),
        ..base(
            "night-box-shine",
            "Night Box Shine",
            Podcast,
            "Inter",
            700,
            0.052,
            "Podcast box with a mint word and a soft shine passing through it.",
        )
    });
}
