//! Captions behind the speaker, end to end through the real ffmpeg pipeline.
//! Needs `--features matte` and VAAKYA_MATTE_MODEL + VAAKYA_MATTE_PHOTO (a portrait JPG); skips otherwise.
//! VAAKYA_BEHIND_OUT=<dir> also writes off/on proof frames.
#![cfg(feature = "matte")]

use std::path::PathBuf;
use std::process::Command;

use vaakya_core::Word;
use vaakya_render::fonts::FontDb;
use vaakya_render::video::{self, Aspect, Output, RenderRequest};

fn ffmpeg(args: &[&str]) {
    let st = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y"])
        .args(args)
        .status()
        .unwrap();
    assert!(st.success(), "ffmpeg {args:?}");
}

fn frame_at(path: &std::path::Path, t: f64, out_png: Option<PathBuf>) -> Vec<u8> {
    if let Some(p) = out_png {
        ffmpeg(&[
            "-ss",
            &format!("{t}"),
            "-i",
            path.to_str().unwrap(),
            "-frames:v",
            "1",
            p.to_str().unwrap(),
        ]);
    }
    let raw = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-ss", &format!("{t}"), "-i"])
        .arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output()
        .unwrap();
    assert!(raw.status.success());
    raw.stdout
}

#[test]
fn captions_hide_behind_the_person() {
    let (Some(model), Some(photo)) = (
        std::env::var_os("VAAKYA_MATTE_MODEL"),
        std::env::var_os("VAAKYA_MATTE_PHOTO"),
    ) else {
        eprintln!("skip: VAAKYA_MATTE_MODEL / VAAKYA_MATTE_PHOTO not set");
        return;
    };
    let out_dir = std::env::var_os("VAAKYA_BEHIND_OUT").map(PathBuf::from);
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("talk.mp4");
    // A 2 s "talking head": the portrait with a slow horizontal drift, plus a tone for audio.
    ffmpeg(&[
        "-loop",
        "1",
        "-i",
        photo.to_str().unwrap(),
        "-f",
        "lavfi",
        "-i",
        "sine=f=330:d=2",
        "-vf",
        "scale=720:-2,crop=iw-16:ih:8+6*sin(t*2):0,fps=30,format=yuv420p",
        "-t",
        "2",
        "-c:v",
        "libx264",
        "-threads",
        "1",
        "-c:a",
        "aac",
        "-shortest",
        clip.to_str().unwrap(),
    ]);
    let words = vec![
        Word::new("BEHIND", 0.10, 0.90),
        Word::new("THE", 0.90, 1.30),
        Word::new("SPEAKER", 1.30, 1.95),
    ];
    let db = FontDb::open_default().expect("font pack");
    // Big caption across the middle of the frame so it overlaps the person.
    let overrides = serde_json::json!({ "font": { "size": 0.16 }, "position": { "y": 0.42, "max_width": 0.98, "safe_zone": false } });
    let mut reports = vec![];
    let mut outs = vec![];
    for (k, on) in [false, true].into_iter().enumerate() {
        let out = dir.path().join(format!("out{k}.mp4"));
        let req = RenderRequest {
            input: Some(clip.clone()),
            output_path: out.clone(),
            words: words.clone(),
            preset: Some("plain-speak".into()),
            overrides: Some(overrides.clone()),
            aspect: Aspect::Portrait,
            resolution: 720,
            fps: 30,
            output: Output::Mp4,
            behind_subject: on,
            matte_model: Some(PathBuf::from(&model)),
            ..RenderRequest::default()
        };
        let r = video::render(&db, &req).unwrap();
        eprintln!(
            "behind={on}: {}x{} frames {} drawn {} matted {} in {:.1}s",
            r.width, r.height, r.frames, r.frames_drawn, r.frames_matted, r.render_secs
        );
        reports.push(r);
        outs.push(out);
    }
    assert_eq!(reports[0].frames_matted, 0);
    assert!(reports[1].frames_matted > 0, "matte never ran");
    let (w, h) = (reports[0].width as usize, reports[0].height as usize);

    // Person alpha on the source frame at the same time, through the same fit, from the matte crate directly.
    let t = 1.0;
    let src_png = dir.path().join("src.png");
    ffmpeg(&[
        "-ss",
        &format!("{t}"),
        "-i",
        clip.to_str().unwrap(),
        "-vf",
        &format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"
        ),
        "-frames:v",
        "1",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        src_png.to_str().unwrap(),
    ]);
    let src = std::fs::read(&src_png).unwrap();
    let (iw, ih) = vaakya_matte::infer_size(w as u32, h as u32, 320);
    let m = vaakya_matte::Matte::load(std::path::Path::new(&model), iw, ih).unwrap();
    let person = m.alpha(&src, w as u32, h as u32).unwrap();

    let png = |n: &str| {
        out_dir.as_ref().map(|d| {
            std::fs::create_dir_all(d).unwrap();
            d.join(n)
        })
    };
    let off = frame_at(&outs[0], t, png("behind-off.png"));
    let on = frame_at(&outs[1], t, png("behind-on.png"));
    assert_eq!(off.len(), w * h * 3);
    let (mut changed, mut changed_in_person) = (0usize, 0usize);
    for i in 0..w * h {
        let d: i32 = (0..3)
            .map(|c| (off[i * 3 + c] as i32 - on[i * 3 + c] as i32).abs())
            .sum();
        if d > 60 {
            changed += 1;
            if person[i] > 64 {
                changed_in_person += 1;
            }
        }
    }
    let frac = changed_in_person as f32 / changed.max(1) as f32;
    eprintln!("pixels changed by behind-subject at t={t}: {changed} ({:.1}% of frame), {:.1}% of them on the person", 100.0 * changed as f32 / (w * h) as f32, 100.0 * frac);
    assert!(
        changed > (w * h) / 200,
        "behind-subject changed almost nothing ({changed} px)"
    );
    assert!(
        frac > 0.9,
        "changes leak outside the person ({:.1}%)",
        100.0 * frac
    );
}

/// Editor export path: a timeline (video + music + caption lane with `behind_subject`) renders in two passes
/// and the result differs from the in-front version only because the person now covers caption pixels.
#[test]
fn timeline_export_puts_captions_behind_the_person() {
    use vaakya_render::timeline::{render_timeline, TimelineRequest};
    let (Some(model), Some(photo)) = (
        std::env::var_os("VAAKYA_MATTE_MODEL"),
        std::env::var_os("VAAKYA_MATTE_PHOTO"),
    ) else {
        eprintln!("skip: VAAKYA_MATTE_MODEL / VAAKYA_MATTE_PHOTO not set");
        return;
    };
    let _ = model; // the renderer reads VAAKYA_MATTE_MODEL itself on this path
    let dir = tempfile::tempdir().unwrap();
    let clip = dir.path().join("talk.mp4");
    ffmpeg(&[
        "-loop",
        "1",
        "-i",
        photo.to_str().unwrap(),
        "-f",
        "lavfi",
        "-i",
        "sine=f=330:d=2",
        "-vf",
        "scale=720:-2,crop=iw-16:ih:8+6*sin(t*2):0,fps=30,format=yuv420p",
        "-t",
        "2",
        "-c:v",
        "libx264",
        "-threads",
        "1",
        "-c:a",
        "aac",
        "-shortest",
        clip.to_str().unwrap(),
    ]);
    let music = dir.path().join("m.wav");
    ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=220:sample_rate=44100:duration=2",
        music.to_str().unwrap(),
    ]);
    let db = FontDb::open_default().expect("font pack");
    let mut outs = vec![];
    for (k, on) in [false, true].into_iter().enumerate() {
        let req: TimelineRequest = serde_json::from_value(serde_json::json!({
            "timeline": { "aspect": "9:16", "tracks": [
                {"kind": "video", "clips": [{"id": "v", "src": clip}]},
                {"kind": "music", "clips": [{"src": music, "start": 0.0, "volume": 0.5}]},
                {"kind": "caption", "caption": {
                    "words": [{"text": "BEHIND", "start": 0.1, "end": 0.9}, {"text": "THE", "start": 0.9, "end": 1.3}, {"text": "SPEAKER", "start": 1.3, "end": 1.95}],
                    "preset": "plain-speak",
                    "overrides": { "font": { "size": 0.16 }, "position": { "y": 0.42, "max_width": 0.98, "safe_zone": false } },
                    "behind_subject": on
                }}
            ]},
            "export": { "container": "mp4", "codec": "h264", "resolution": 720, "fps": 30 },
            "entitlements": { "max_height": 1080, "max_fps": 30, "watermark": false }
        }))
        .unwrap();
        let out = dir.path().join(format!("tl{k}.mp4"));
        let r = render_timeline(&db, &req, &out).unwrap();
        eprintln!(
            "timeline behind={on}: {}x{} warnings {:?}",
            r.width, r.height, r.warnings
        );
        assert!(
            !r.warnings.iter().any(|w| w.contains("no frame needed")),
            "{:?}",
            r.warnings
        );
        outs.push(out);
    }
    let a = frame_at(&outs[0], 1.0, None);
    let b = frame_at(&outs[1], 1.0, None);
    assert_eq!(a.len(), b.len());
    let changed = a
        .chunks(3)
        .zip(b.chunks(3))
        .filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| p.abs_diff(*q) > 40))
        .count();
    eprintln!("pixels changed by behind-subject: {changed}");
    assert!(
        changed > 500,
        "behind-subject made no visible difference ({changed} px)"
    );
    // audio survived both passes
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "a",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
        ])
        .arg(&outs[1])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&probe.stdout).contains("audio"));
}
