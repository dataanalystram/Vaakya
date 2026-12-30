//! Renders a still of every preset (Roman + Devanagari sample) to <out>/<id>.png and times a
//! 1080×1920 burn-in of a 6 s clip. Usage: cargo run -p vaakya-render --example style_sheet -- <out>
use std::path::PathBuf;
use vaakya_core::segment::SegmentParams;
use vaakya_core::Word;
use vaakya_render::{presets, video, FontDb, Rgba};

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "style_sheet".into()),
    );
    std::fs::create_dir_all(&out).unwrap();
    let db = FontDb::open_default().unwrap();
    let mut t = 0.1;
    let roman: Vec<Word> = ["Every", "word", "lands", "on", "time"]
        .iter()
        .map(|w| {
            let x = Word::new(w, t, t + 0.32);
            t += 0.36;
            x
        })
        .collect();
    let dev: Vec<Word> = ["नमस्ते", "दोस्तों", "आज", "शुरू"]
        .iter()
        .enumerate()
        .map(|(i, w)| Word::new(w, 0.1 + i as f64 * 0.36, 0.42 + i as f64 * 0.36))
        .collect();
    for s in presets::all() {
        let mut s2 = s.clone();
        s2.position.y = 0.5;
        for (tag, ws) in [("roman", &roman), ("deva", &dev)] {
            let png = video::still_png(
                &db,
                &s2,
                ws,
                0.62,
                360,
                640,
                Some(Rgba::rgb(0x2A, 0x2C, 0x31)),
                &SegmentParams::default(),
            )
            .unwrap();
            std::fs::write(out.join(format!("{}_{tag}.png", s.id)), png).unwrap();
        }
    }
    println!("wrote {} presets", presets::all().len());
}
