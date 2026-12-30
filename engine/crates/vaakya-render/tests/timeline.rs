//! Multi-track timeline + export matrix + media edge cases, all against real ffmpeg.
use std::path::{Path, PathBuf};
use std::process::Command;
use vaakya_render::media::inspect;
use vaakya_render::timeline::{
    kf_expr, render_timeline, Container, ExportSettings, Quality, TimelineRequest, VideoCodec,
};
use vaakya_render::FontDb;

fn ff(args: &[&str]) {
    let o = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "ffmpeg {:?}: {}",
        args,
        String::from_utf8_lossy(&o.stderr)
    );
}

fn probe_json(p: &Path) -> serde_json::Value {
    let o = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
        ])
        .arg(p)
        .output()
        .unwrap();
    serde_json::from_slice(&o.stdout).unwrap()
}

fn stream<'a>(v: &'a serde_json::Value, kind: &str) -> Option<&'a serde_json::Value> {
    v["streams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["codec_type"] == kind)
}

fn clip(dir: &Path, name: &str, color: &str, secs: f64, freq: u32) -> PathBuf {
    let p = dir.join(name);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={color}:s=320x240:r=30:d={secs}"),
        "-f",
        "lavfi",
        "-i",
        &format!("sine=frequency={freq}:sample_rate=48000:duration={secs}"),
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-shortest",
        p.to_str().unwrap(),
    ]);
    p
}

fn db() -> FontDb {
    FontDb::open_default().expect("font pack")
}

#[test]
fn keyframe_expression_is_piecewise_linear() {
    let e = kf_expr(&[(0.0, 0.0), (1.0, 1.0)], 2.0);
    assert!(e.starts_with("if(lt(t,2.0000),0.00000,"), "{e}");
    assert!(e.contains("(t-2.0000)/1.0000"), "{e}");
    assert_eq!(kf_expr(&[], 0.0), "0");
}

#[test]
fn media_edge_cases_normal_rotation_vfr_hdr_unsupported_long() {
    let d = tempfile::tempdir().unwrap();
    let a = clip(d.path(), "a.mp4", "red", 1.0, 440);
    let m = inspect(&a).unwrap();
    assert!(
        m.has_video && m.has_audio && !m.vfr && !m.hdr && m.rotation == 0,
        "{m:?}"
    );
    assert_eq!((m.width, m.height), (320, 240));

    // rotation: phone footage tagged 90°
    let rot = d.path().join("rot.mp4");
    ff(&[
        "-display_rotation",
        "90",
        "-i",
        a.to_str().unwrap(),
        "-c",
        "copy",
        rot.to_str().unwrap(),
    ]);
    let m = inspect(&rot).unwrap();
    assert_eq!(m.rotation.abs(), 90, "{m:?}");
    assert_eq!((m.width, m.height), (240, 320));
    assert!(m.warnings.iter().any(|w| w.contains("rotated")));

    // variable frame rate: 30 fps for 1 s then 10 fps
    let vfr = d.path().join("vfr.mkv");
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=s=160x120:r=30:d=2",
        "-vf",
        "setpts='if(lt(N,30),N/30,1+(N-30)/10)/TB'",
        "-fps_mode",
        "vfr",
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        vfr.to_str().unwrap(),
    ]);
    let m = inspect(&vfr).unwrap();
    assert!(m.vfr, "{m:?}");

    // HDR (PQ, BT.2020, 10-bit HEVC)
    let hdr = d.path().join("hdr.mp4");
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=s=320x240:r=24:d=1",
        "-c:v",
        "libx265",
        "-pix_fmt",
        "yuv420p10le",
        "-x265-params",
        // signal HDR in the HEVC VUI too: some ffmpeg builds (7.1 Debian) drop -color_* for libx265
        "log-level=error:colorprim=bt2020:transfer=smpte2084:colormatrix=bt2020nc",
        "-color_primaries",
        "bt2020",
        "-color_trc",
        "smpte2084",
        "-colorspace",
        "bt2020nc",
        hdr.to_str().unwrap(),
    ]);
    let m = inspect(&hdr).unwrap();
    assert!(m.hdr && m.bit_depth >= 10, "{m:?}");

    // unsupported / damaged
    let junk = d.path().join("junk.mp4");
    std::fs::write(
        &junk,
        (0..20000u32)
            .map(|i| (i * 7919 % 251) as u8)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let e = inspect(&junk).unwrap_err().to_string();
    assert!(e.contains("unsupported"), "{e}");

    // very long (3 h 10 min) audio: probed quickly, flagged
    let long = d.path().join("long.opus");
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "anullsrc=r=8000:cl=mono",
        "-t",
        "11400",
        "-c:a",
        "libopus",
        "-b:a",
        "6k",
        long.to_str().unwrap(),
    ]);
    let m = inspect(&long).unwrap();
    assert!(m.duration > 11000.0 && !m.has_video, "{m:?}");
    assert!(m.warnings.iter().any(|w| w.contains("very long")));
    assert!(!m.warnings.iter().any(|w| w.contains("no audio")));
}

#[test]
fn multitrack_timeline_renders_with_transitions_music_ducking_text_keyframes_and_captions() {
    let d = tempfile::tempdir().unwrap();
    let a = clip(d.path(), "a.mp4", "red", 2.0, 440);
    let b = clip(d.path(), "b.mp4", "blue", 2.0, 660);
    let music = d.path().join("m.wav");
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=220:sample_rate=44100:duration=6",
        music.to_str().unwrap(),
    ]);
    let hdr = d.path().join("hdr.mp4");
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc=s=320x240:r=24:d=1",
        "-c:v",
        "libx265",
        "-pix_fmt",
        "yuv420p10le",
        "-x265-params",
        // signal HDR in the HEVC VUI too: some ffmpeg builds (7.1 Debian) drop -color_* for libx265
        "log-level=error:colorprim=bt2020:transfer=smpte2084:colormatrix=bt2020nc",
        "-color_primaries",
        "bt2020",
        "-color_trc",
        "smpte2084",
        "-colorspace",
        "bt2020nc",
        hdr.to_str().unwrap(),
    ]);
    let req: TimelineRequest = serde_json::from_value(serde_json::json!({
        "timeline": {
            "aspect": "9:16",
            "tracks": [
                {"kind": "video", "clips": [
                    {"id": "c1", "src": a, "in": 0.2, "out": 1.8, "filter": "warm", "fade_in": 0.3},
                    {"id": "c2", "src": b, "in": 0.0, "out": 2.0, "speed": 2.0, "transition": {"kind": "fade", "duration": 0.4}, "adjust": {"brightness": 0.05, "contrast": 1.1, "saturation": 1.2}},
                    {"id": "c3", "src": hdr, "transition": {"kind": "wipeleft", "duration": 0.3}, "fit": "cover"}
                ]},
                {"kind": "music", "clips": [{"src": music, "start": 0.0, "out": 4.0, "volume": 0.6, "fade_out": 1.0}]},
                {"kind": "text", "clips": [{"start": 0.2, "end": 2.2, "text": {"text": "Hello नमस्ते", "size": 0.06, "color": "#FFD400", "outline": 3},
                    "keyframes": [{"t": 0.0, "opacity": 0.0, "scale": 0.8}, {"t": 0.5, "opacity": 1.0, "scale": 1.0}]}]},
                {"kind": "caption", "caption": {"words": [
                    {"text": "first", "start": 0.3, "end": 0.7}, {"text": "words", "start": 0.8, "end": 1.2}, {"text": "here", "start": 1.3, "end": 1.8}
                ]}}
            ]
        },
        "export": {"container": "mp4", "codec": "h264", "resolution": 360, "fps": 24, "quality": "draft"},
        "entitlements": {"max_height": 1080, "max_fps": 60, "watermark": true}
    }))
    .unwrap();
    let out = d.path().join("out.mp4");
    let r = render_timeline(&db(), &req, &out).unwrap();
    // 1.6 + 1.0 - 0.4 + 1.0 - 0.3 = 2.9 s video; music ends at 4.0 → total 4.0
    assert!((r.duration - 4.0).abs() < 0.05, "{r:?}");
    assert!(r.warnings.iter().any(|w| w.contains("HDR")));
    let v = probe_json(&out);
    let vs = stream(&v, "video").unwrap();
    assert_eq!(vs["codec_name"], "h264");
    assert_eq!(
        (
            vs["width"].as_u64().unwrap(),
            vs["height"].as_u64().unwrap()
        ),
        (360, 640)
    );
    assert_eq!(vs["r_frame_rate"], "24/1");
    assert_eq!(stream(&v, "audio").unwrap()["codec_name"], "aac");
    let dur: f64 = v["format"]["duration"].as_str().unwrap().parse().unwrap();
    assert!((dur - 4.0).abs() < 0.15, "{dur}");
    // frame at 0.5 s is reddish (first clip, warm filter), frame at 3.5 s is the padded background
    let px = |t: &str| -> Vec<u8> {
        let o = Command::new("ffmpeg")
            .args(["-v", "error", "-ss", t, "-i"])
            .arg(&out)
            .args([
                "-frames:v",
                "1",
                "-vf",
                "crop=20:20:10:300,scale=1:1",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgb24",
                "-",
            ])
            .output()
            .unwrap();
        o.stdout
    };
    let p = px("0.5");
    assert!(p[0] > 150 && p[2] < 90, "{p:?}");
}

#[test]
fn export_matrix_codecs_containers_audio_only_and_plan_clamps() {
    let d = tempfile::tempdir().unwrap();
    let a = clip(d.path(), "a.mp4", "green", 1.0, 500);
    let base = |ex: serde_json::Value, ent_h: u32, ent_fps: u32| -> TimelineRequest {
        serde_json::from_value(serde_json::json!({
            "timeline": {"aspect": "16:9", "tracks": [{"kind": "video", "clips": [{"src": a}]}]},
            "export": ex,
            "entitlements": {"max_height": ent_h, "max_fps": ent_fps, "watermark": false}
        }))
        .unwrap()
    };
    let cases: Vec<(serde_json::Value, &str, Option<&str>, Option<&str>)> = vec![
        (
            serde_json::json!({"container": "mp4", "codec": "h265", "resolution": 240, "fps": 30}),
            "mp4",
            Some("hevc"),
            Some("aac"),
        ),
        (
            serde_json::json!({"container": "mov", "codec": "prores", "resolution": 240, "fps": 24}),
            "mov",
            Some("prores"),
            Some("pcm_s16le"),
        ),
        (
            serde_json::json!({"container": "webm", "codec": "vp9", "resolution": 240, "fps": 30, "quality": "draft"}),
            "webm",
            Some("vp9"),
            Some("opus"),
        ),
        (
            serde_json::json!({"container": "mp4", "codec": "h264", "resolution": 240, "fps": 30, "bitrate_kbps": 800}),
            "mp4",
            Some("h264"),
            Some("aac"),
        ),
        (
            serde_json::json!({"container": "m4a"}),
            "m4a",
            None,
            Some("aac"),
        ),
        (
            serde_json::json!({"container": "mp3"}),
            "mp3",
            None,
            Some("mp3"),
        ),
        (
            serde_json::json!({"container": "wav"}),
            "wav",
            None,
            Some("pcm_s16le"),
        ),
    ];
    for (i, (ex, ext, vc, ac)) in cases.into_iter().enumerate() {
        let out = d.path().join(format!("o{i}.{ext}"));
        render_timeline(&db(), &base(ex.clone(), 1080, 60), &out)
            .unwrap_or_else(|e| panic!("{ex}: {e}"));
        let v = probe_json(&out);
        assert_eq!(
            stream(&v, "video").map(|s| s["codec_name"].as_str().unwrap().to_string()),
            vc.map(str::to_string),
            "{ex}"
        );
        assert_eq!(
            stream(&v, "audio").map(|s| s["codec_name"].as_str().unwrap().to_string()),
            ac.map(str::to_string),
            "{ex}"
        );
    }
    // plan clamps: ask 4K60, plan allows 720p30
    let out = d.path().join("clamp.mp4");
    let r = render_timeline(
        &db(),
        &base(
            serde_json::json!({"resolution": 2160, "fps": 60, "quality": "draft"}),
            720,
            30,
        ),
        &out,
    )
    .unwrap();
    assert_eq!((r.width, r.height, r.fps), (1280, 720, 30));
    assert_eq!(r.clamped.len(), 2);
    // invalid combination
    let bad = base(
        serde_json::json!({"container": "webm", "codec": "h264"}),
        1080,
        30,
    );
    assert!(render_timeline(&db(), &bad, &d.path().join("x.webm")).is_err());
    let s = ExportSettings {
        container: Container::Mp4,
        codec: VideoCodec::Prores,
        quality: Quality::High,
        ..Default::default()
    };
    assert!(s.validate().is_err());
}
