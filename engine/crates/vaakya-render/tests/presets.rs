//! Preset library contract: size floor, uniqueness, clean-room naming, fonts present in the launch pack
//! (manifest entry *and* files on disk), and every preset painting a frame without error.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use vaakya_core::segment::{segment, SegmentParams};
use vaakya_core::Word;
use vaakya_render::fonts::FontDb;
use vaakya_render::presets;
use vaakya_render::spec::Group;
use vaakya_render::video::{self, draw_frame, prepare};
use vaakya_render::Rgba;

const MIN_PRESETS: usize = 120;

fn words() -> Vec<Word> {
    vec![
        Word::new("Every", 0.20, 0.50),
        Word::new("word", 0.55, 0.85),
        Word::new("lands", 0.90, 1.20),
        Word::new("on", 1.25, 1.40),
        Word::new("time", 1.45, 1.80),
    ]
}

#[test]
fn at_least_120_presets_with_unique_ids_and_names() {
    let all = presets::all();
    assert!(
        all.len() >= MIN_PRESETS,
        "only {} presets (need ≥{MIN_PRESETS})",
        all.len()
    );
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for s in &all {
        assert!(ids.insert(s.id.clone()), "duplicate id {}", s.id);
        assert!(
            names.insert(s.name.to_lowercase()),
            "duplicate name {}",
            s.name
        );
        assert!(
            s.id.chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'),
            "id {} must be kebab-case",
            s.id
        );
        s.validate().unwrap();
        assert!(presets::get(&s.id).is_some());
    }
    for g in Group::ALL {
        let n = all.iter().filter(|s| s.group == g).count();
        assert!(n >= 5, "group {:?} ({}) has only {n}", g, g.label());
    }
}

#[test]
fn names_are_original_clean_room() {
    for s in presets::all() {
        let name = s.name.to_lowercase();
        assert!(
            !presets::FORBIDDEN_NAMES.contains(&name.as_str()),
            "forbidden name {}",
            s.name
        );
        let hay = format!(
            "{} {} {} {}",
            s.id,
            name,
            s.description.to_lowercase(),
            s.tags.join(" ").to_lowercase()
        );
        for t in presets::FORBIDDEN_TOKENS {
            assert!(
                !hay.contains(t),
                "{}: contains competitor token {t:?}",
                s.id
            );
        }
    }
    // group labels are generic categories ("Minimal", "Editorial"), but never a brand
    for g in Group::ALL {
        let l = g.label().to_lowercase();
        for t in presets::FORBIDDEN_TOKENS {
            assert!(!l.contains(t), "group label {l} contains {t:?}");
        }
    }
}

#[test]
fn every_preset_font_is_listed_in_manifest_with_files_on_disk() {
    let dir = FontDb::default_dir();
    let text = std::fs::read_to_string(dir.join("manifest.json")).expect("fonts/manifest.json");
    let m: serde_json::Value = serde_json::from_str(&text).unwrap();
    let fams = m["families"].as_array().expect("families");
    let mut by_name: HashMap<String, &serde_json::Value> = HashMap::new();
    for f in fams {
        by_name.insert(f["family"].as_str().unwrap().to_lowercase(), f);
    }
    let db = FontDb::open_default().expect("font pack");
    let mut missing = vec![];
    for s in presets::all() {
        let fam = std::iter::once(&s.font.family).chain(s.font.fallback.iter());
        for name in fam {
            let Some(f) = by_name.get(&name.to_lowercase()) else {
                missing.push(format!("{}: {name} not in manifest.json", s.id));
                continue;
            };
            for file in f["files"].as_array().unwrap() {
                let rel = file["file"].as_str().unwrap();
                if !Path::new(&dir).join(rel).is_file() {
                    missing.push(format!("{}: {name} file {rel} missing", s.id));
                }
            }
            assert!(db.family(name).is_some(), "{}: FontDb lacks {name}", s.id);
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn every_preset_renders_a_frame_without_error() {
    let db = FontDb::open_default().expect("font pack");
    let ws = words();
    for s in presets::all() {
        let png = video::still_png(
            &db,
            &s,
            &ws,
            1.0,
            216,
            384,
            Some(Rgba::rgb(40, 40, 40)),
            &SegmentParams::default(),
        )
        .unwrap_or_else(|e| panic!("{}: {e}", s.id));
        assert!(png.len() > 500, "{}", s.id);
        let sp = SegmentParams {
            max_words: s.max_words,
            ..SegmentParams::default()
        };
        let cues = segment(&ws, &sp);
        let prep = prepare(&db, &s, &ws, &cues, 216, 384, 30);
        let mut pm = tiny_skia::Pixmap::new(216, 384).unwrap();
        let drew = [0.45, 1.0, 1.5].iter().any(|&t| {
            draw_frame(&mut pm, &prep, t, &[]);
            pm.pixels().iter().any(|p| p.alpha() > 0)
        });
        assert!(drew, "{} painted nothing", s.id);
    }
}
