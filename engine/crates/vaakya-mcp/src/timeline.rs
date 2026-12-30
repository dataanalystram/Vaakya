//! Pure edits on a project's multi-track timeline JSON (the `timeline` field Payload stores and the
//! engine renders; schema = vaakya-render `Timeline`). Video clips play end to end in lane order;
//! audio/music/text clips sit at `start` on the timeline. Source times are `in`/`out` (seconds).

use serde_json::{json, Map, Value};

pub type EditResult<T> = Result<T, String>;

pub const LANES: &[&str] = &["video", "audio", "music", "text", "caption"];

pub fn new_id(prefix: &str) -> String {
    let u = uuid::Uuid::new_v4().simple().to_string();
    format!("{prefix}-{}", &u[..8])
}

/// The engine path of a project's main media (upload → enginePath, else engineMediaPath).
pub fn project_media_path(project: &Value) -> Option<String> {
    if let Some(p) = project
        .get("upload")
        .and_then(|u| u.get("enginePath"))
        .and_then(Value::as_str)
    {
        return Some(p.to_string());
    }
    project
        .get("engineMediaPath")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// Same default the web editor uses when the user has not touched the multi-track editor.
pub fn default_timeline(project: &Value) -> Value {
    let src = project_media_path(project);
    let clips = match src {
        Some(s) => json!([{ "id": "main", "src": s, "in": 0 }]),
        None => json!([]),
    };
    json!({
        "aspect": project.get("aspect").and_then(Value::as_str).unwrap_or("9:16"),
        "background": project.get("background").and_then(Value::as_str).unwrap_or("#14161a"),
        "tracks": [
            { "kind": "video", "clips": clips },
            { "kind": "music", "clips": [] },
            { "kind": "text", "clips": [] },
            { "kind": "caption", "caption": { "words": [], "preset": project.get("stylePreset").and_then(Value::as_str).unwrap_or("plain-speak") } }
        ]
    })
}

/// The project's timeline, or the default one when it has none (or a malformed one).
pub fn timeline_of(project: &Value) -> Value {
    match project.get("timeline") {
        Some(t) if t.get("tracks").map(Value::is_array).unwrap_or(false) => t.clone(),
        _ => default_timeline(project),
    }
}

fn tracks_mut(tl: &mut Value) -> EditResult<&mut Vec<Value>> {
    tl.get_mut("tracks")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| "Timeline has no tracks.".to_string())
}

/// Index of the first lane of `kind`, creating it (below the caption lane) when missing.
fn lane_index(tl: &mut Value, kind: &str) -> EditResult<usize> {
    let tracks = tracks_mut(tl)?;
    if let Some(i) = tracks
        .iter()
        .position(|t| t.get("kind").and_then(Value::as_str) == Some(kind))
    {
        return Ok(i);
    }
    let at = tracks
        .iter()
        .position(|t| t.get("kind").and_then(Value::as_str) == Some("caption"))
        .unwrap_or(tracks.len());
    tracks.insert(at, json!({ "kind": kind, "clips": [] }));
    Ok(at)
}

fn clips_mut(track: &mut Value) -> &mut Vec<Value> {
    if !track.get("clips").map(Value::is_array).unwrap_or(false) {
        track["clips"] = json!([]);
    }
    track["clips"].as_array_mut().expect("clips array")
}

fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

fn finite_nonneg(name: &str, v: f64) -> EditResult<f64> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("{name} must be a number ≥ 0"))
    }
}

fn check_in_out(inp: f64, out: Option<f64>) -> EditResult<()> {
    finite_nonneg("in", inp)?;
    if let Some(o) = out {
        finite_nonneg("out", o)?;
        if o <= inp {
            return Err(format!("out ({o}) must be after in ({inp})"));
        }
    }
    Ok(())
}

pub fn check_speed(s: f64) -> EditResult<f64> {
    if s.is_finite() && (0.25..=4.0).contains(&s) {
        Ok(s)
    } else {
        Err("speed must be between 0.25 and 4".into())
    }
}

pub fn check_volume(v: f64) -> EditResult<f64> {
    if v.is_finite() && (0.0..=2.0).contains(&v) {
        Ok(v)
    } else {
        Err("volume must be between 0 (silent) and 2 (double)".into())
    }
}

pub struct VideoClip {
    pub src: String,
    pub src_in: f64,
    pub out: Option<f64>,
    pub speed: f64,
    pub volume: f64,
    /// 0-based position in the video lane; None = append at the end.
    pub position: Option<usize>,
    pub transition: Option<(String, f64)>,
}

pub fn add_video_clip(tl: &mut Value, c: VideoClip) -> EditResult<String> {
    check_in_out(c.src_in, c.out)?;
    check_speed(c.speed)?;
    check_volume(c.volume)?;
    let li = lane_index(tl, "video")?;
    let id = new_id("v");
    let mut clip =
        json!({ "id": id, "src": c.src, "in": c.src_in, "speed": c.speed, "volume": c.volume });
    if let Some(o) = c.out {
        clip["out"] = json!(o);
    }
    if let Some((kind, d)) = c.transition {
        if !(d > 0.0 && d <= 3.0) {
            return Err("transition duration must be between 0 and 3 seconds".into());
        }
        clip["transition"] = json!({ "kind": kind, "duration": d });
    }
    let clips = clips_mut(&mut tracks_mut(tl)?[li]);
    let pos = c.position.unwrap_or(clips.len()).min(clips.len());
    clips.insert(pos, clip);
    Ok(id)
}

pub struct AudioClip {
    pub src: String,
    pub start: f64,
    pub src_in: f64,
    pub out: Option<f64>,
    pub volume: f64,
    pub fade_in: f64,
    pub fade_out: f64,
}

pub fn add_audio_clip(tl: &mut Value, lane: &str, c: AudioClip) -> EditResult<String> {
    finite_nonneg("start", c.start)?;
    check_in_out(c.src_in, c.out)?;
    check_volume(c.volume)?;
    finite_nonneg("fade_in", c.fade_in)?;
    finite_nonneg("fade_out", c.fade_out)?;
    let li = lane_index(tl, lane)?;
    let id = new_id(if lane == "music" { "m" } else { "a" });
    let mut clip = json!({ "id": id, "src": c.src, "start": c.start, "in": c.src_in, "volume": c.volume, "fade_in": c.fade_in, "fade_out": c.fade_out });
    if let Some(o) = c.out {
        clip["out"] = json!(o);
    }
    clips_mut(&mut tracks_mut(tl)?[li]).push(clip);
    Ok(id)
}

pub fn valid_colour(s: &str) -> bool {
    let h = s.strip_prefix('#').unwrap_or("");
    matches!(h.len(), 3 | 4 | 6 | 8) && h.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn add_text_clip(
    tl: &mut Value,
    start: f64,
    end: f64,
    style: Map<String, Value>,
) -> EditResult<String> {
    finite_nonneg("start", start)?;
    if !(end.is_finite() && end > start) {
        return Err("end must be after start".into());
    }
    let text = style
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if text.is_empty() || text.chars().count() > 500 {
        return Err("text must be 1–500 characters".into());
    }
    for k in ["color", "box_color"] {
        if let Some(c) = style.get(k).and_then(Value::as_str) {
            if !valid_colour(c) {
                return Err(format!("{k} must be a hex colour like #ffffff"));
            }
        }
    }
    for (k, lo, hi) in [
        ("x", 0.0, 1.0),
        ("y", 0.0, 1.0),
        ("size", 0.01, 0.3),
        ("outline", 0.0, 0.05),
    ] {
        if let Some(v) = style.get(k) {
            let f = v.as_f64().ok_or(format!("{k} must be a number"))?;
            if !(lo..=hi).contains(&f) {
                return Err(format!("{k} must be between {lo} and {hi}"));
            }
        }
    }
    let li = lane_index(tl, "text")?;
    let id = new_id("t");
    let mut st = style;
    st.insert("text".into(), json!(text));
    clips_mut(&mut tracks_mut(tl)?[li])
        .push(json!({ "id": id, "start": start, "end": end, "text": Value::Object(st) }));
    Ok(id)
}

/// (lane index, clip index, lane kind) of a clip id.
fn locate(tl: &Value, clip_id: &str) -> EditResult<(usize, usize, String)> {
    let tracks = tl
        .get("tracks")
        .and_then(Value::as_array)
        .ok_or("Timeline has no tracks.")?;
    for (ti, t) in tracks.iter().enumerate() {
        if let Some(clips) = t.get("clips").and_then(Value::as_array) {
            if let Some(ci) = clips
                .iter()
                .position(|c| c.get("id").and_then(Value::as_str) == Some(clip_id))
            {
                return Ok((
                    ti,
                    ci,
                    t.get("kind")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                ));
            }
        }
    }
    let known: Vec<String> = clip_ids(tl);
    Err(format!(
        "No clip with id '{clip_id}'. Clips on this timeline: {}",
        if known.is_empty() {
            "none".into()
        } else {
            known.join(", ")
        }
    ))
}

pub fn clip_ids(tl: &Value) -> Vec<String> {
    tl.get("tracks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|t| {
            t.get("clips")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|c| c.get("id").and_then(Value::as_str).map(str::to_string))
        .collect()
}

fn clip_mut(tl: &mut Value, ti: usize, ci: usize) -> &mut Value {
    &mut tl["tracks"][ti]["clips"][ci]
}

/// Splits a clip `at` seconds after its own start on the timeline. Returns (left id, right id).
pub fn split(tl: &mut Value, clip_id: &str, at: f64) -> EditResult<(String, String)> {
    let (ti, ci, kind) = locate(tl, clip_id)?;
    if !(at.is_finite() && at > 0.0) {
        return Err("at must be > 0 seconds (measured from the clip's start)".into());
    }
    let orig = clip_mut(tl, ti, ci).clone();
    let mut left = orig.clone();
    let mut right = orig.clone();
    let right_id = new_id(
        kind.chars()
            .next()
            .map(|c| c.to_string())
            .as_deref()
            .unwrap_or("c"),
    );
    right["id"] = json!(right_id);
    if kind == "text" {
        let start = num(&orig, "start").unwrap_or(0.0);
        let end = num(&orig, "end").ok_or("This text clip has no end time.")?;
        let cut = start + at;
        if cut >= end {
            return Err(format!(
                "at ({at}s) is past the clip's length ({:.3}s)",
                end - start
            ));
        }
        left["end"] = json!(cut);
        right["start"] = json!(cut);
    } else {
        let speed = num(&orig, "speed").unwrap_or(1.0);
        let src_in = num(&orig, "in").unwrap_or(0.0);
        let cut_src = src_in + at * speed;
        if let Some(out) = num(&orig, "out") {
            if cut_src >= out {
                return Err(format!(
                    "at ({at}s) is past the clip's length ({:.3}s)",
                    (out - src_in) / speed
                ));
            }
        }
        left["out"] = json!(cut_src);
        right["in"] = json!(cut_src);
        left["fade_out"] = json!(0.0);
        right["fade_in"] = json!(0.0);
        if let Some(m) = right.as_object_mut() {
            m.remove("transition");
        }
        if kind != "video" {
            right["start"] = json!(num(&orig, "start").unwrap_or(0.0) + at);
        }
    }
    let clips = tl["tracks"][ti]["clips"].as_array_mut().expect("clips");
    clips[ci] = left;
    clips.insert(ci + 1, right);
    Ok((clip_id.to_string(), right_id))
}

/// Sets source in/out (video/audio/music) or start/end (text).
pub fn trim(tl: &mut Value, clip_id: &str, a: Option<f64>, b: Option<f64>) -> EditResult<String> {
    let (ti, ci, kind) = locate(tl, clip_id)?;
    let clip = clip_mut(tl, ti, ci);
    if a.is_none() && b.is_none() {
        return Err("Give in and/or out (or start/end for text clips).".into());
    }
    if kind == "text" {
        let start = a.unwrap_or_else(|| num(clip, "start").unwrap_or(0.0));
        let end = b.or_else(|| num(clip, "end")).ok_or("end is required")?;
        finite_nonneg("start", start)?;
        if end <= start {
            return Err("end must be after start".into());
        }
        clip["start"] = json!(start);
        clip["end"] = json!(end);
    } else {
        let inp = a.unwrap_or_else(|| num(clip, "in").unwrap_or(0.0));
        let out = b.or_else(|| num(clip, "out"));
        check_in_out(inp, out)?;
        clip["in"] = json!(inp);
        if let Some(o) = out {
            clip["out"] = json!(o);
        }
    }
    Ok(kind)
}

pub fn set_speed(tl: &mut Value, clip_id: &str, speed: f64) -> EditResult<()> {
    check_speed(speed)?;
    let (ti, ci, kind) = locate(tl, clip_id)?;
    if kind == "text" {
        return Err("Text clips have no speed.".into());
    }
    clip_mut(tl, ti, ci)["speed"] = json!(speed);
    Ok(())
}

pub fn set_clip_volume(tl: &mut Value, clip_id: &str, volume: f64) -> EditResult<()> {
    check_volume(volume)?;
    let (ti, ci, kind) = locate(tl, clip_id)?;
    if kind == "text" {
        return Err("Text clips have no sound.".into());
    }
    clip_mut(tl, ti, ci)["volume"] = json!(volume);
    Ok(())
}

/// Mutes/unmutes every lane of `kind` (video, audio, music).
pub fn set_lane_muted(tl: &mut Value, kind: &str, muted: bool) -> EditResult<usize> {
    if !["video", "audio", "music"].contains(&kind) {
        return Err("lane must be video, audio or music".into());
    }
    let mut n = 0;
    for t in tracks_mut(tl)?.iter_mut() {
        if t.get("kind").and_then(Value::as_str) == Some(kind) {
            t["muted"] = json!(muted);
            n += 1;
        }
    }
    if n == 0 {
        return Err(format!("This timeline has no {kind} lane."));
    }
    Ok(n)
}

/// Compact view for tool results: lanes with their clips (no caption words).
pub fn summary(tl: &Value) -> Value {
    let lanes: Vec<Value> = tl
        .get("tracks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|t| {
            let kind = t.get("kind").and_then(Value::as_str).unwrap_or("?");
            if kind == "caption" {
                let c = t.get("caption").cloned().unwrap_or(Value::Null);
                return json!({ "kind": "caption", "preset": c.get("preset").cloned().unwrap_or(Value::Null), "hidden": t.get("hidden").cloned().unwrap_or(json!(false)) });
            }
            let clips: Vec<Value> = t
                .get("clips")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|c| {
                    let mut m = Map::new();
                    for k in ["id", "src", "in", "out", "start", "end", "speed", "volume", "fade_in", "fade_out", "transition"] {
                        if let Some(v) = c.get(k) {
                            m.insert(k.into(), v.clone());
                        }
                    }
                    if let Some(txt) = c.get("text").and_then(|t| t.get("text")) {
                        m.insert("text".into(), txt.clone());
                    }
                    Value::Object(m)
                })
                .collect();
            json!({ "kind": kind, "muted": t.get("muted").cloned().unwrap_or(json!(false)), "clips": clips })
        })
        .collect();
    json!({ "aspect": tl.get("aspect").cloned().unwrap_or(json!("9:16")), "lanes": lanes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tl() -> Value {
        default_timeline(
            &json!({ "upload": { "enginePath": "u/1/a.mp4" }, "stylePreset": "bold-pop" }),
        )
    }

    #[test]
    fn default_has_main_clip() {
        let t = tl();
        assert_eq!(t["tracks"][0]["clips"][0]["src"], "u/1/a.mp4");
        assert_eq!(t["tracks"][3]["caption"]["preset"], "bold-pop");
        assert_eq!(
            timeline_of(&json!({"timeline": {"bad": 1}}))["tracks"][0]["kind"],
            "video"
        );
    }

    #[test]
    fn split_video_and_text() {
        let mut t = tl();
        t["tracks"][0]["clips"][0]["out"] = json!(10.0);
        t["tracks"][0]["clips"][0]["speed"] = json!(2.0);
        let (_, r) = split(&mut t, "main", 2.0).unwrap();
        assert_eq!(t["tracks"][0]["clips"][0]["out"], 4.0);
        assert_eq!(t["tracks"][0]["clips"][1]["in"], 4.0);
        assert_eq!(t["tracks"][0]["clips"][1]["id"], r);
        assert!(split(&mut t, "main", 3.0).is_err()); // left is now 2 s long at 2x
        let mut s = Map::new();
        s.insert("text".into(), json!("Hi"));
        let id = add_text_clip(&mut t, 1.0, 5.0, s).unwrap();
        let (_, r2) = split(&mut t, &id, 1.5).unwrap();
        let (ti, ci, _) = locate(&t, &r2).unwrap();
        assert_eq!(t["tracks"][ti]["clips"][ci]["start"], 2.5);
    }

    #[test]
    fn validation() {
        let mut t = tl();
        assert!(set_speed(&mut t, "main", 9.0).is_err());
        assert!(set_clip_volume(&mut t, "main", -1.0).is_err());
        assert!(trim(&mut t, "main", Some(5.0), Some(2.0)).is_err());
        assert!(trim(&mut t, "nope", Some(1.0), None)
            .unwrap_err()
            .contains("main"));
        let mut s = Map::new();
        s.insert("text".into(), json!("x"));
        s.insert("color".into(), json!("red"));
        assert!(add_text_clip(&mut t, 0.0, 1.0, s).is_err());
        assert_eq!(set_lane_muted(&mut t, "music", true).unwrap(), 1);
        assert!(set_lane_muted(&mut t, "audio", true).is_err());
    }

    #[test]
    fn music_lane_created_before_captions() {
        let mut t = json!({ "tracks": [ {"kind": "video", "clips": []}, {"kind": "caption", "caption": {"words": []}} ] });
        add_audio_clip(
            &mut t,
            "music",
            AudioClip {
                src: "library/music/x.m4a".into(),
                start: 0.0,
                src_in: 0.0,
                out: None,
                volume: 0.3,
                fade_in: 1.0,
                fade_out: 1.0,
            },
        )
        .unwrap();
        assert_eq!(t["tracks"][1]["kind"], "music");
        assert_eq!(t["tracks"][2]["kind"], "caption");
    }
}
