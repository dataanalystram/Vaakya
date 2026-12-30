//! Style engine tests: preset library hygiene, font pack coverage (tofu), frame painting, and real
//! ffmpeg renders of a short clip checked frame by frame.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use vaakya_core::segment::{segment, SegmentParams};
use vaakya_core::trim::{Cut, CutReason, TrimPlan};
use vaakya_core::Word;
use vaakya_render::fonts::{FontDb, Script};
use vaakya_render::presets;
use vaakya_render::raster::WordOverride;
use vaakya_render::spec::Group;
use vaakya_render::video::{
    self, draw_frame, prepare, Aspect, Entitlements, Output, RenderRequest,
};
use vaakya_render::Rgba;

fn db() -> FontDb {
    FontDb::open_default().expect("font pack (run scripts/fetch_fonts.py)")
}

fn words() -> Vec<Word> {
    vec![
        Word::new("Every", 0.20, 0.50),
        Word::new("word", 0.55, 0.85),
        Word::new("lands", 0.90, 1.20),
        Word::new("on", 1.25, 1.40),
        Word::new("time", 1.45, 1.80),
    ]
}

/// Indic + Roman sample per script (gold-set style sentences).
const SAMPLES: &[(&str, &str)] = &[
    ("Latin", "Namaste doston, aaj hum shuru karte hain"),
    ("Devanagari", "नमस्ते दोस्तों आज हम क्षेत्र श्रृंखला"),
    ("Bengali", "নমস্কার বন্ধুরা আজ আমরা ক্ষমা"),
    ("Gurmukhi", "ਸਤ ਸ੍ਰੀ ਅਕਾਲ ਦੋਸਤੋ"),
    ("Gujarati", "નમસ્તે મિત્રો આજે ક્ષમા"),
    ("Odia", "ନମସ୍କାର ବନ୍ଧୁମାନେ"),
    ("Tamil", "வணக்கம் நண்பர்களே இன்று க்ஷ"),
    ("Telugu", "నమస్కారం స్నేహితులారా క్ష"),
    ("Kannada", "ನಮಸ್ಕಾರ ಸ್ನೇಹಿತರೆ ಕ್ಷ"),
    ("Malayalam", "നമസ്കാരം സുഹൃത്തുക്കളേ ക്ഷ"),
    ("Arabic", "السلام علیکم دوستو آج"),
];

#[test]
fn preset_library_is_large_original_and_valid() {
    let all = presets::all();
    assert!(all.len() >= 120, "only {} presets", all.len());
    let ids: HashSet<_> = all.iter().map(|s| s.id.clone()).collect();
    let names: HashSet<_> = all.iter().map(|s| s.name.to_lowercase()).collect();
    assert_eq!(ids.len(), all.len(), "duplicate ids");
    assert_eq!(names.len(), all.len(), "duplicate names");
    for s in &all {
        s.validate().unwrap();
        assert!(
            !presets::FORBIDDEN_NAMES.contains(&s.name.to_lowercase().as_str()),
            "forbidden name {}",
            s.name
        );
        assert!(!s.description.is_empty(), "{} needs a description", s.id);
    }
    for g in Group::ALL {
        let n = all.iter().filter(|s| s.group == g).count();
        assert!(n >= 5, "group {:?} has {n}", g);
    }
    // search
    assert!(presets::search("neon").len() >= 5);
    assert!(presets::search("devanagari")
        .iter()
        .any(|s| s.id == "rangoli-pop"));
}

#[test]
fn every_preset_font_is_in_the_pack_and_never_tofus() {
    let db = db();
    let mut failures = vec![];
    for s in presets::all() {
        assert!(
            db.family(&s.font.family).is_some(),
            "{}: font {} missing",
            s.id,
            s.font.family
        );
        let chain = db.chain(
            &s.font.family,
            &s.font.fallback,
            s.font.weight,
            s.font.italic,
        );
        for (script, text) in SAMPLES {
            for w in text.split_whitespace() {
                let t = s.case.apply(w);
                if FontDb::pick(&chain, &t).is_none() {
                    failures.push(format!("{} / {script}: {t}", s.id));
                }
            }
        }
    }
    assert!(failures.is_empty(), "tofu: {failures:?}");
}

#[test]
fn script_fallback_prefers_matching_font() {
    let db = db();
    let chain = db.chain("Anton", &[], 400, false);
    assert_eq!(FontDb::pick(&chain, "hello").unwrap().family, "Anton");
    let dev = FontDb::pick(&chain, "नमस्ते").unwrap();
    assert_eq!(dev.family, Script::Devanagari.display());
    let ta = FontDb::pick(&chain, "வணக்கம்").unwrap();
    assert_eq!(ta.family, Script::Tamil.display());
}

#[test]
fn font_search_by_name_category_and_script() {
    let db = db();
    assert_eq!(db.search("anton", None)[0].family, "Anton");
    assert!(db.search("", Some("Tamil")).len() >= 5);
    assert!(db.search("handwriting", None).len() >= 10);
    assert!(db.families.len() >= 150, "pack has {}", db.families.len());
}

fn alpha_count(pm: &tiny_skia::Pixmap) -> usize {
    pm.pixels().iter().filter(|p| p.alpha() > 0).count()
}

#[test]
fn frames_show_captions_only_during_cues_and_highlight_active_word() {
    let db = db();
    let mut style = presets::get("plain-speak").unwrap();
    style.active.color = Some(Rgba::rgb(255, 0, 0));
    style.stroke = None;
    let ws = words();
    let cues = segment(&ws, &SegmentParams::default());
    let prep = prepare(&db, &style, &ws, &cues, 360, 640, 30);
    let mut pm = tiny_skia::Pixmap::new(360, 640).unwrap();
    assert!(!draw_frame(&mut pm, &prep, 0.05, &[]));
    assert_eq!(alpha_count(&pm), 0);
    assert!(draw_frame(&mut pm, &prep, 0.6, &[]));
    assert!(alpha_count(&pm) > 500);
    let red = pm
        .pixels()
        .iter()
        .filter(|p| p.alpha() == 255 && p.red() > 200 && p.green() < 40 && p.blue() < 40)
        .count();
    let white = pm
        .pixels()
        .iter()
        .filter(|p| p.alpha() == 255 && p.red() > 230 && p.green() > 230 && p.blue() > 230)
        .count();
    assert!(red > 50, "active word should be red ({red})");
    assert!(white > 100, "other words white ({white})");
    // Per-word override hides word 0 → fewer pixels
    let before = alpha_count(&pm);
    draw_frame(
        &mut pm,
        &prep,
        0.6,
        &[WordOverride {
            index: 0,
            hidden: Some(true),
            ..Default::default()
        }],
    );
    assert!(alpha_count(&pm) < before);
    // after the last cue: blank
    assert!(!draw_frame(&mut pm, &prep, 5.0, &[]));
}

#[test]
fn every_preset_draws_a_frame() {
    let db = db();
    let ws = words();
    for s in presets::all() {
        let png = video::still_png(
            &db,
            &s,
            &ws,
            1.0,
            270,
            480,
            Some(Rgba::rgb(40, 40, 40)),
            &SegmentParams::default(),
        )
        .unwrap();
        assert!(png.len() > 1000, "{}", s.id);
        let sp = SegmentParams {
            max_words: s.max_words,
            ..SegmentParams::default()
        };
        let cues = segment(&ws, &sp);
        let prep = prepare(&db, &s, &ws, &cues, 270, 480, 30);
        let mut pm = tiny_skia::Pixmap::new(270, 480).unwrap();
        // sample a few times (animations must settle into visible text)
        let visible = [0.45, 1.0, 1.5].iter().any(|&t| {
            draw_frame(&mut pm, &prep, t, &[]);
            alpha_count(&pm) > 200
        });
        assert!(visible, "{} draws nothing", s.id);
    }
}

#[test]
fn indic_caption_renders_without_tofu() {
    let db = db();
    let s = presets::get("haldi-glow").unwrap();
    let ws = vec![
        Word::new("नमस्ते", 0.0, 0.5),
        Word::new("दोस्तों,", 0.5, 1.0),
        Word::new("क्षमा", 1.0, 1.5),
    ];
    let cues = segment(&ws, &SegmentParams::default());
    let prep = prepare(&db, &s, &ws, &cues, 360, 640, 30);
    assert!(!prep.tofu);
    let mut pm = tiny_skia::Pixmap::new(360, 640).unwrap();
    assert!(draw_frame(&mut pm, &prep, 0.7, &[]));
}

fn ffmpeg(args: &[&str]) {
    let st = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y"])
        .args(args)
        .status()
        .unwrap();
    assert!(st.success(), "ffmpeg {args:?}");
}

/// A 2 s 320×240 solid-blue clip with a tone (landscape source → reframed to 9:16).
fn clip(dir: &Path) -> PathBuf {
    let p = dir.join("clip.mp4");
    ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "color=c=0x2040C0:s=320x240:r=30:d=2",
        "-f",
        "lavfi",
        "-i",
        "sine=f=440:d=2",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-shortest",
        p.to_str().unwrap(),
    ]);
    p
}

/// Decode the frame at `t` as RGB24.
fn frame_rgb(path: &Path, t: f64, w: u32, h: u32) -> Vec<u8> {
    let out = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-ss", &format!("{t:.3}"), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout.len(), (w * h * 3) as usize);
    out.stdout
}

fn count(rgb: &[u8], pred: impl Fn(u8, u8, u8) -> bool) -> usize {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .filter(|p| pred(p[0], p[1], p[2]))
        .count()
}

#[test]
fn burn_in_real_clip_and_check_frames() {
    let dir = tempfile::tempdir().unwrap();
    let input = clip(dir.path());
    let out = dir.path().join("out.mp4");
    let db = db();
    let req = RenderRequest {
        input: Some(input),
        output_path: out.clone(),
        words: words(),
        preset: Some("plain-speak".into()),
        overrides: Some(
            serde_json::json!({"active": {"color": "#FF0000"}, "font": {"size": 0.09}}),
        ),
        aspect: Aspect::Vertical,
        background: Rgba::rgb(0, 0, 0),
        resolution: 720,
        fps: 30,
        output: Output::Mp4,
        entitlements: Entitlements {
            max_height: 1080,
            max_fps: 30,
            watermark: false,
        },
        ..RenderRequest::default()
    };
    let rep = video::render(&db, &req).unwrap();
    assert_eq!((rep.width, rep.height), (720, 1280));
    assert!((rep.duration - 2.0).abs() < 0.1);
    let pr = video::probe(&out).unwrap();
    assert_eq!((pr.width, pr.height), (720, 1280));
    assert!(pr.has_audio);
    // before the first word: blue band in the middle, black letterbox, no white text
    let f0 = frame_rgb(&out, 0.05, 720, 1280);
    assert_eq!(count(&f0, |r, g, b| r > 220 && g > 220 && b > 220), 0);
    let mid = ((640 * 720 + 360) * 3) as usize;
    assert!(
        f0[mid + 2] > 150 && f0[mid] < 80,
        "source video visible in the middle"
    );
    // during "word" (0.55–0.85): white text + red active word
    let f1 = frame_rgb(&out, 0.7, 720, 1280);
    let white = count(&f1, |r, g, b| r > 220 && g > 220 && b > 220);
    let red = count(&f1, |r, g, b| r > 200 && g < 60 && b < 60);
    assert!(white > 800, "white text pixels {white}");
    assert!(red > 300, "red active-word pixels {red}");
    // captions sit in the lower part of the frame (style y=0.70)
    let rows_with_text: Vec<usize> = f1
        .as_chunks::<{ 720 * 3 }>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, row)| count(&row[..], |r, g, b| r > 220 && g > 220 && b > 220) > 3)
        .map(|(i, _)| i)
        .collect();
    let (top, bot) = (rows_with_text[0], *rows_with_text.last().unwrap());
    assert!(top > 640 && bot < 1100, "caption rows {top}..{bot}");
}

#[test]
fn captions_only_alpha_and_colour_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let input = clip(dir.path());
    let db = db();
    for (output, ext, pix) in [
        (Output::AlphaMov, "mov", "yuva444p"),
        (Output::AlphaWebm, "webm", "yuva420p"),
        (
            Output::CaptionsOnColor {
                color: Rgba::rgb(0, 255, 0),
            },
            "mp4",
            "yuv420p",
        ),
    ] {
        let out = dir.path().join(format!("cap.{ext}"));
        let req = RenderRequest {
            input: Some(input.clone()),
            output_path: out.clone(),
            words: words(),
            preset: Some("neon-mela".into()),
            resolution: 480,
            output: output.clone(),
            ..RenderRequest::default()
        };
        video::render(&db, &req).unwrap();
        let o = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=pix_fmt:stream_tags=alpha_mode",
                "-of",
                "default=nw=1",
            ])
            .arg(&out)
            .output()
            .unwrap();
        let s = String::from_utf8_lossy(&o.stdout).to_string();
        if ext == "webm" {
            // VP9 alpha is stored as side data; ffprobe reports yuv420p + alpha_mode=1
            assert!(s.contains("alpha_mode=1") || s.contains("yuva420p"), "{s}");
        } else {
            assert!(s.contains(pix), "{ext}: {s}");
        }
        if let Output::CaptionsOnColor { .. } = output {
            let f = frame_rgb(&out, 0.05, 480, 854);
            assert!(
                count(&f, |r, g, b| g > 200 && r < 60 && b < 60) > 400_000,
                "green background"
            );
        }
    }
}

#[test]
fn plan_limits_are_enforced_and_trim_shortens() {
    let dir = tempfile::tempdir().unwrap();
    let input = clip(dir.path());
    let db = db();
    let plan = TrimPlan {
        duration: 2.0,
        cuts: vec![Cut {
            id: 1,
            start: 1.85,
            end: 2.0,
            reason: CutReason::Silence,
            words: vec![],
            detail: "tail".into(),
            confidence: 1.0,
            active: true,
        }],
    };
    let req = RenderRequest {
        input: Some(input),
        output_path: dir.path().join("lim.mp4"),
        words: words(),
        preset: Some("chai-break".into()),
        resolution: 2160,
        fps: 60,
        trim: Some(plan),
        entitlements: Entitlements {
            max_height: 720,
            max_fps: 30,
            watermark: true,
        },
        ..RenderRequest::default()
    };
    let rep = video::render(&db, &req).unwrap();
    assert_eq!(rep.width, 720);
    assert_eq!(rep.fps, 30);
    assert_eq!(rep.clamped.len(), 2, "{:?}", rep.clamped);
    assert!(rep.trimmed_secs > 0.1);
    assert!(rep.duration < 1.95, "trimmed duration {}", rep.duration);
}

#[test]
fn styled_ass_and_subtitles() {
    let ws = words();
    let cues = segment(&ws, &SegmentParams::default());
    let s = presets::get("loudspeaker").unwrap();
    let a = vaakya_render::ass::to_styled_ass(&cues, &ws, &s, 1080, 1920);
    assert!(a.contains("Style: loudspeaker,Montserrat,"));
    assert!(a.contains("\\kf"));
    assert!(a.contains("Dialogue: 0,0:00:00.20"));
    let srt = vaakya_core::export::to_srt(&cues);
    assert!(srt.starts_with("1\n00:00:00,200 --> "));
    let vtt = vaakya_core::export::to_vtt(&cues, Some(&ws));
    assert!(vtt.starts_with("WEBVTT"));
}
