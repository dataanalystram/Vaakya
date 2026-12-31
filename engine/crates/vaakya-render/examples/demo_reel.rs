//! Demo clips for the README: one short talking-head clip per style (Telugish, Hinglish, Hindi, Telugu), plus
//! captions behind the speaker when built with `--features matte` and VAAKYA_MATTE_MODEL is set.
//!
//!   cargo run --release -p vaakya-render --features matte --example demo_reel -- <portrait.jpg> <out_dir>
//!
//! Writes <out_dir>/<name>.mp4 (720x1280, 30 fps). The README GIFs are made from these with ffmpeg.
use std::path::{Path, PathBuf};
use std::process::Command;
use vaakya_core::Word;
use vaakya_render::video::{self, Aspect, Output, RenderRequest};
use vaakya_render::FontDb;

fn ff(args: &[&str]) {
    let st = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y"])
        .args(args)
        .status()
        .expect("ffmpeg");
    assert!(st.success(), "ffmpeg {args:?}");
}

fn words(text: &str, start: f64, step: f64) -> Vec<Word> {
    text.split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            let s = start + i as f64 * step;
            Word::new(w, s, s + step * 0.9)
        })
        .collect()
}

fn main() {
    let mut a = std::env::args().skip(1);
    let photo = PathBuf::from(a.next().expect("portrait.jpg"));
    let out = PathBuf::from(a.next().unwrap_or_else(|| "demos".into()));
    std::fs::create_dir_all(&out).unwrap();
    let secs = 4.2;
    // a slow push-in on the portrait so it reads as video
    let clip = out.join("_source.mp4");
    ff(&[
        "-loop", "1", "-i", photo.to_str().unwrap(), "-f", "lavfi", "-i", &format!("anullsrc=r=44100:cl=mono:d={secs}"),
        "-vf", "scale=-2:1500,crop=844:1500,zoompan=z='min(zoom+0.0009,1.12)':d=1:x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':s=720x1280:fps=30,format=yuv420p",
        "-t", &secs.to_string(), "-c:v", "libx264", "-preset", "veryfast", "-c:a", "aac", "-shortest", clip.to_str().unwrap(),
    ]);
    // behind-you needs background around the head, so the whole photo sits low in the frame over a
    // stretched, blurred copy of its own top edge (no seam)
    let wide = out.join("_wide.mp4");
    ff(&[
        "-loop", "1", "-i", photo.to_str().unwrap(), "-f", "lavfi", "-i", &format!("anullsrc=r=44100:cl=mono:d={secs}"),
        "-filter_complex", "[0]crop=iw:30:0:0,scale=720:1280,boxblur=20:2[bg];[0]scale=720:-2,format=yuva420p,geq=lum='lum(X,Y)':cb='cb(X,Y)':cr='cr(X,Y)':a='255*min(1,Y/160)'[fg];[bg][fg]overlay=0:H-h,fps=30,format=yuv420p[v]",
        "-map", "[v]", "-map", "1:a", "-t", &secs.to_string(), "-c:v", "libx264", "-preset", "veryfast", "-c:a", "aac", "-shortest", wide.to_str().unwrap(),
    ]);
    let telugish = "Hello friends ee video lo captions ela cheyyalo chuddam";
    let hinglish = "Aaj hum seekhenge best editing tricks bilkul free";
    let hindi = "नमस्ते दोस्तों आज हम कुछ नया सीखेंगे";
    let telugu = "అందరికీ నమస్కారం ఈ వీడియో చూడండి";
    let demos: &[(&str, &str, &str, f64)] = &[
        ("golden-hook", "golden-hook", telugish, 0.38),
        ("pill-chase", "pill-chase", hinglish, 0.42),
        ("shine-line", "shine-line", telugish, 0.38),
        ("shonen-shout", "shonen-shout", hinglish, 0.42),
        ("kawaii-pop", "kawaii-pop", telugish, 0.38),
        ("crayon-box", "crayon-box", hinglish, 0.42),
        ("filmi-dhamaka", "filmi-dhamaka", hindi, 0.5),
        ("stair-step", "stair-step", telugish, 0.38),
        ("telugu-native", "golden-hook", telugu, 0.6),
        ("mega-word", "mega-word", hinglish, 0.42),
    ];
    let db = FontDb::open_default().expect("font pack");
    let model = std::env::var_os("VAAKYA_MATTE_MODEL").map(PathBuf::from);
    let mut jobs: Vec<(String, String, Vec<Word>, bool)> = demos
        .iter()
        .map(|(name, preset, text, step)| {
            (
                name.to_string(),
                preset.to_string(),
                words(text, 0.2, *step),
                false,
            )
        })
        .collect();
    if cfg!(feature = "matte") && model.is_some() {
        jobs.push((
            "behind-you".into(),
            "golden-hook".into(),
            words("CAPTIONS BEHIND YOU", 0.3, 0.9),
            true,
        ));
    }
    for (name, preset, ws, behind) in jobs {
        let dst = out.join(format!("{name}.mp4"));
        // behind-you uses a big centred caption so it crosses the person
        let overrides = behind.then(|| {
            serde_json::json!({ "font": { "size": 0.11 }, "position": { "y": 0.40, "max_width": 0.98, "safe_zone": false } })
        });
        let r = video::render(
            &db,
            &RenderRequest {
                input: Some(if behind { wide.clone() } else { clip.clone() }),
                output_path: dst.clone(),
                words: ws,
                preset: Some(preset.clone()),
                overrides,
                aspect: Aspect::Vertical,
                resolution: 720,
                fps: 30,
                output: Output::Mp4,
                behind_subject: behind,
                matte_model: model.clone(),
                ..RenderRequest::default()
            },
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        println!(
            "{name}: {}x{} {} frames, {} matted, {:.1}s",
            r.width, r.height, r.frames, r.frames_matted, r.render_secs
        );
        assert!(Path::new(&dst).exists());
    }
}
