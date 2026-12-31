//! Golden hashes for the caption renderer with `behind_subject` OFF.
//!
//! The constants were recorded on the code *before* the behind-the-speaker feature existed (commit
//! 159b963 + this test only). Any change to these bytes means the feature leaked into the default path.
//! Re-print with `VAAKYA_GOLDEN_PRINT=1 cargo test -p vaakya-render --test golden_off -- --nocapture`.

use sha2::{Digest, Sha256};
use std::process::Command;
use vaakya_core::segment::{segment, SegmentParams};
use vaakya_core::Word;
use vaakya_render::fonts::FontDb;
use vaakya_render::presets;
use vaakya_render::video::{self, draw_frame, prepare, still_png, Aspect, Output, RenderRequest};
use vaakya_render::Rgba;

const PRESETS: &[&str] = &[
    "plain-speak",
    "neon-mela",
    "thunder-block",
    "rangoli-pop",
    "typewriter-diary",
];

fn words() -> Vec<Word> {
    vec![
        Word::new("नमस्ते", 0.20, 0.50),
        Word::new("doston", 0.55, 0.85),
        Word::new("every", 0.90, 1.20),
        Word::new("word", 1.25, 1.40),
        Word::new("lands", 1.45, 1.80),
    ]
}

fn hex(d: impl AsRef<[u8]>) -> String {
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn check(name: &str, got: &str, want: &str) {
    if std::env::var("VAAKYA_GOLDEN_PRINT").is_ok() {
        println!("GOLDEN {name} = {got}");
        return;
    }
    assert_eq!(got, want, "golden hash changed: {name}");
}

fn preset_ids() -> Vec<String> {
    let all: Vec<String> = presets::all().into_iter().map(|s| s.id).collect();
    PRESETS
        .iter()
        .map(|p| {
            if all.iter().any(|a| a == p) {
                p.to_string()
            } else {
                panic!("preset {p} missing; ids start {:?}", &all[..5])
            }
        })
        .collect()
}

#[test]
fn preset_json_is_unchanged() {
    let mut h = Sha256::new();
    for s in presets::all() {
        h.update(serde_json::to_vec(&s).unwrap());
    }
    check("presets_json", &hex(h.finalize()), GOLDEN_PRESETS_JSON);
}

#[test]
fn stills_and_raw_frames_are_unchanged() {
    let db = FontDb::open_default().expect("font pack");
    let ws = words();
    let mut stills = Sha256::new();
    let mut frames = Sha256::new();
    for id in preset_ids() {
        let style = presets::get(&id).unwrap();
        for t in [0.3, 0.7, 1.5] {
            let png = still_png(
                &db,
                &style,
                &ws,
                t,
                360,
                640,
                Some(Rgba::rgb(0x20, 0x30, 0x40)),
                &SegmentParams::default(),
            )
            .unwrap();
            stills.update(&png);
        }
        let cues = segment(&ws, &SegmentParams::default());
        let prep = prepare(&db, &style, &ws, &cues, 360, 640, 30);
        let mut pm = tiny_skia::Pixmap::new(360, 640).unwrap();
        for i in 0..60 {
            draw_frame(&mut pm, &prep, i as f64 / 30.0, &[]);
            frames.update(pm.data());
        }
    }
    check("stills_png", &hex(stills.finalize()), GOLDEN_STILLS);
    check("raw_frames", &hex(frames.finalize()), GOLDEN_FRAMES);
}

fn ffmpeg(args: &[&str]) {
    let st = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y"])
        .args(args)
        .status()
        .unwrap();
    assert!(st.success(), "ffmpeg {args:?}");
}

#[test]
fn burn_in_mp4_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("clip.mp4");
    ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc2=s=320x240:r=30:d=2",
        "-f",
        "lavfi",
        "-i",
        "sine=f=440:d=2",
        "-c:v",
        "libx264",
        "-threads",
        "1",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-shortest",
        input.to_str().unwrap(),
    ]);
    let db = FontDb::open_default().expect("font pack");
    // Decode the burn-in output to raw frames and hash those (container metadata such as the
    // encoder string may legitimately differ between ffmpeg builds; the pixels must not).
    let mut hashes = vec![];
    for run in 0..2 {
        let out = dir.path().join(format!("out{run}.mp4"));
        let req = RenderRequest {
            input: Some(input.clone()),
            output_path: out.clone(),
            words: words(),
            preset: Some("plain-speak".into()),
            aspect: Aspect::Vertical,
            resolution: 360,
            fps: 30,
            output: Output::Mp4,
            ..RenderRequest::default()
        };
        video::render(&db, &req).unwrap();
        let raw = Command::new("ffmpeg")
            .args(["-nostdin", "-v", "error", "-i"])
            .arg(&out)
            .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .output()
            .unwrap();
        assert!(raw.status.success());
        hashes.push(hex(Sha256::digest(&raw.stdout)));
    }
    assert_eq!(
        hashes[0], hashes[1],
        "burn-in is not deterministic run to run"
    );
    // x264/ffmpeg builds differ between machines (the CI runner's decode differs from the sandbox's), so
    // the pixel hash of an encoded file is only pinned where it was recorded; the pure-Rust raw-frame
    // hashes above pin the caption pixels everywhere.
    if std::env::var("VAAKYA_GOLDEN_MP4").is_ok() {
        check("burn_in_mp4_frames", &hashes[0], GOLDEN_MP4);
    }
}

// Re-recorded 2026-12-31 for two intended changes, neither from behind_subject: 38 new presets (the
// JSON hash covers every preset) and the active-word reflow (neighbours move apart when the active word
// scales up, so words no longer overlap). behind_subject stays off in all of these.
const GOLDEN_PRESETS_JSON: &str =
    "f6866a216f93d3438965ec3e030b0dcbbc1c9cf1b9bae3e4394631df1033994e";
const GOLDEN_STILLS: &str = "5d8604460155ee3a15f432bece16274989ca3fecef54de4fdf0d6b50fc5e4fb3";
const GOLDEN_FRAMES: &str = "bf526571a22c406ed513afe472766d645a6faa0654d21434d9ea4490b0d52abf";
const GOLDEN_MP4: &str = "97830bdb349ec88bdd6f0b8124629c42779a539a6fffd581835d8d7e52db69c8";
