//! Frame rasterizer: paints the captions visible at time `t` into a transparent RGBA frame.
//! Order per caption: line plates → glow → shadow → active-word plate → stroke → fill → underline.

use crate::color::Rgba;
use crate::layout::{CueLayout, PlacedWord};
use crate::spec::{Display, Enter, Fill, SpectrumBy, StyleSpec, WordMotion};
use tiny_skia::{
    FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path, PathBuilder,
    Pixmap, Point, Rect, Shader, SpreadMode, Stroke, Transform,
};

/// Per-word overrides from the editor ("selected words" styling).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WordOverride {
    pub index: usize,
    pub color: Option<Rgba>,
    pub scale: Option<f32>,
    pub hidden: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct WordAnim {
    opacity: f32,
    dx: f32,
    dy: f32,
    scale: f32,
    /// Fraction of clusters visible (typewriter), 1 = all.
    reveal: f32,
    /// Seconds since this word/caption entered — drives per-char staggering.
    since: f32,
    active: bool,
    upcoming: bool,
    /// Sweep progress through the active word 0..1.
    sweep: f32,
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

fn bounce(t: f32) -> f32 {
    // 0 → peak → 0 with a small second hop
    let t = t.clamp(0.0, 1.0);
    if t < 0.6 {
        (t / 0.6 * std::f32::consts::PI).sin()
    } else {
        0.25 * ((t - 0.6) / 0.4 * std::f32::consts::PI).sin()
    }
}

/// Entrance transform for progress `p` (0..1).
fn enter_anim(e: Enter, p: f32, px: f32) -> (f32, f32, f32, f32) {
    // (opacity, dx, dy, scale)
    let q = ease_out(p);
    match e {
        Enter::None | Enter::Typewriter | Enter::PerChar | Enter::Stairs | Enter::Scatter => {
            (1.0, 0.0, 0.0, 1.0)
        }
        Enter::Fade => (q, 0.0, 0.0, 1.0),
        Enter::SlideUp => (q, 0.0, (1.0 - q) * 0.45 * px, 1.0),
        Enter::SlideDown => (q, 0.0, -(1.0 - q) * 0.45 * px, 1.0),
        Enter::SlideLeft => (q, (1.0 - q) * 0.8 * px, 0.0, 1.0),
        Enter::Pop => ((p * 3.0).min(1.0), 0.0, 0.0, 0.55 + 0.45 * ease_out_back(p)),
        Enter::Bounce => (
            (p * 3.0).min(1.0),
            0.0,
            -bounce(p) * 0.35 * px + (1.0 - (p * 4.0).min(1.0)) * 0.3 * px,
            1.0,
        ),
        Enter::Zoom => (q, 0.0, 0.0, 1.25 - 0.25 * q),
    }
}

fn word_anim(
    style: &StyleSpec,
    cue: &CueLayout,
    pw: &PlacedWord,
    next_start: f64,
    t: f64,
) -> WordAnim {
    let w = &pw.word;
    let a = &style.animation;
    let d = a.duration.max(0.01) as f64;
    let per_word_enter = matches!(style.display, Display::Build | Display::SingleWord);
    let enter_t0 = if per_word_enter { w.start } else { cue.start };
    let p = ((t - enter_t0) / d) as f32;
    let (mut opacity, mut dx, mut dy, mut scale) = enter_anim(a.enter, p, cue.px);
    if matches!(a.enter, Enter::Stairs | Enter::Scatter) {
        // staggered per word, in reading order within the cue
        let i = cue
            .words
            .iter()
            .position(|x| x.word.index == pw.word.index)
            .unwrap_or(0) as f32;
        let pi = ((t - enter_t0) as f32 - i * 0.07) / d as f32;
        let q = ease_out(pi);
        opacity = (pi * 2.5).clamp(0.0, 1.0);
        if a.enter == Enter::Stairs {
            dy += (1.0 - q) * 0.6 * cue.px;
        } else {
            // deterministic scatter: each word gets its own direction
            let h = (pw.word.index as u32).wrapping_mul(2_654_435_761);
            let ax = ((h & 0xff) as f32 / 127.5) - 1.0;
            let ay = (((h >> 8) & 0xff) as f32 / 127.5) - 1.0;
            dx += (1.0 - q) * ax * 1.6 * cue.px;
            dy += (1.0 - q) * ay * 1.6 * cue.px;
            scale *= 0.6 + 0.4 * q;
        }
    }
    let active_end = next_start.min(cue.end).max(w.end);
    let active = t >= w.start && t < active_end;
    let upcoming = t < w.start;
    if per_word_enter && upcoming {
        opacity = 0.0;
    }
    if style.display == Display::SingleWord && !active {
        // in gaps keep the last spoken word on screen until the next one starts
        let last_spoken = t >= w.start && t < next_start.min(cue.end);
        if !last_spoken {
            opacity = 0.0;
        }
    }
    if a.exit_fade > 0.0 {
        let rem = (cue.end - t) as f32;
        if rem < a.exit_fade {
            opacity *= (rem / a.exit_fade).clamp(0.0, 1.0);
        }
    }
    let mut sweep = 0.0;
    if active {
        let k = (t - w.start) as f32;
        scale *= style.active.scale;
        match a.word {
            WordMotion::None => {}
            WordMotion::Pop => {
                let pp = (k / 0.16).clamp(0.0, 1.0);
                scale *= 1.0 + 0.14 * (pp * std::f32::consts::PI).sin();
            }
            WordMotion::Bounce => dy -= bounce(k / 0.3) * 0.16 * cue.px,
            WordMotion::Lift => dy -= ease_out(k / 0.12) * 0.07 * cue.px,
            WordMotion::Sweep | WordMotion::Shine => {
                sweep = (((t - w.start) / (active_end - w.start).max(0.05)) as f32).clamp(0.0, 1.0)
            }
        }
    }
    let since = (t - enter_t0) as f32;
    let reveal = match a.enter {
        Enter::Typewriter => {
            // each word types itself out over min(its duration, 0.3 s) from its start
            let dur = ((w.end - w.start) as f32).clamp(0.05, 0.3);
            ((t - w.start) as f32 / dur).clamp(0.0, 1.0)
        }
        _ => 1.0,
    };
    WordAnim {
        opacity: opacity.clamp(0.0, 1.0),
        dx,
        dy,
        scale,
        reveal,
        since,
        active,
        upcoming,
        sweep,
    }
}

/// A word scaled up (active highlight, pop, a per-word override) grows around its centre and would cover
/// the spaces next to it. Push the other words on its line apart by the growth, half each side, so a
/// line never reads as "BESTEDITING" and stays centred.
fn reflow_scaled(cue: &CueLayout, mut st: Vec<(usize, WordAnim)>) -> Vec<(usize, WordAnim)> {
    let n = st.len();
    for i in 0..n {
        let (ki, ref ai) = st[i];
        let g = (ai.scale - 1.0).max(0.0) * cue.words[ki].word.width / 2.0;
        if g <= 0.01 || ai.opacity <= 0.003 {
            continue;
        }
        let (li, xi) = (cue.words[ki].line, cue.words[ki].x);
        for j in 0..n {
            let kj = st[j].0;
            if j == i || cue.words[kj].line != li {
                continue;
            }
            if cue.words[kj].x < xi {
                st[j].1.dx -= g;
            } else {
                st[j].1.dx += g;
            }
        }
    }
    st
}

fn word_transform(pw: &PlacedWord, an: &WordAnim, px: f32, rot: Transform) -> Transform {
    let cx = pw.word.width / 2.0;
    let cy = -0.33 * px;
    let s = an.scale;
    Transform::from_row(
        s,
        0.0,
        0.0,
        s,
        pw.x + an.dx + cx * (1.0 - s),
        pw.baseline + an.dy + cy * (1.0 - s),
    )
    .post_concat(rot)
}

fn solid(c: Rgba, opacity: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c.with_alpha((c.a as f32 * opacity).round() as u8).to_skia());
    p.anti_alias = true;
    p
}

fn with_opacity(c: Rgba, o: f32) -> tiny_skia::Color {
    c.with_alpha((c.a as f32 * o).round().clamp(0.0, 255.0) as u8)
        .to_skia()
}

/// Fill paint of a word (in word-local space).
fn fill_paint(
    style: &StyleSpec,
    pw: &PlacedWord,
    line: (f32, f32, f32),
    an: &WordAnim,
    ov: Option<&WordOverride>,
    px: f32,
) -> Paint<'static> {
    let o = an.opacity;
    let base: Option<Rgba> = ov.and_then(|v| v.color);
    if let Some(c) = base {
        return solid(c, o);
    }
    if an.upcoming {
        if let Some(c) = style.upcoming {
            return solid(c, o);
        }
    }
    if an.active && style.animation.word != WordMotion::Sweep {
        if let Some(c) = style.active.color {
            return solid(c, o);
        }
    }
    let mut paint = match &style.fill {
        Fill::Solid { color } => solid(*color, o),
        Fill::Duotone { a, b } => solid(
            if pw.word.index.is_multiple_of(2) {
                *a
            } else {
                *b
            },
            o,
        ),
        Fill::Spectrum { colors, .. } => solid(colors[pw.word.index % colors.len()], o),
        Fill::Gradient { colors, angle } => {
            // gradient spans the whole line; convert line coords to word-local
            let (lx0, lx1, _) = line;
            let (x0, x1) = (lx0 - pw.x, lx1 - pw.x);
            let rad = angle.to_radians();
            let (cx, cy) = ((x0 + x1) / 2.0, -0.33 * px);
            let half_w = (x1 - x0) / 2.0;
            let half_h = 0.5 * px;
            let (dx, dy) = (rad.cos() * half_w, rad.sin() * half_h);
            let stops: Vec<GradientStop> = colors
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    GradientStop::new(i as f32 / (colors.len() - 1) as f32, with_opacity(*c, o))
                })
                .collect();
            Paint {
                anti_alias: true,
                shader: LinearGradient::new(
                    Point::from_xy(cx - dx, cy - dy),
                    Point::from_xy(cx + dx, cy + dy),
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                )
                .unwrap_or(Shader::SolidColor(with_opacity(colors[0], o))),
                ..Paint::default()
            }
        }
    };
    if an.active && style.animation.word == WordMotion::Shine {
        // light band (white, 35 % of the word wide) gliding left to right over the word's own colour
        let base = style.active.color.unwrap_or_else(|| style.fill.primary());
        let w = pw.word.width.max(1.0);
        let c = an.sweep.clamp(0.0, 1.0) * 1.4 - 0.2;
        let band = 0.175;
        let mut stops = vec![GradientStop::new(0.0, with_opacity(base, o))];
        for (pos, col) in [
            (c - band, base),
            (c, Rgba::rgb(255, 255, 255)),
            (c + band, base),
        ] {
            if pos > 0.0 && pos < 1.0 {
                stops.push(GradientStop::new(pos, with_opacity(col, o)));
            }
        }
        stops.push(GradientStop::new(1.0, with_opacity(base, o)));
        if let Some(sh) = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(w, 0.0),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = sh;
        }
    }
    if an.active && style.animation.word == WordMotion::Sweep {
        let hi = style.active.color.unwrap_or(Rgba::rgb(255, 214, 10));
        let lo = style.upcoming.unwrap_or_else(|| style.fill.primary());
        let w = pw.word.width.max(1.0);
        let p = an.sweep.clamp(0.001, 0.999);
        paint.shader = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(w, 0.0),
            vec![
                GradientStop::new(0.0, with_opacity(hi, o)),
                GradientStop::new(p, with_opacity(hi, o)),
                GradientStop::new((p + 0.001).min(1.0), with_opacity(lo, o)),
                GradientStop::new(1.0, with_opacity(lo, o)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap_or(Shader::SolidColor(with_opacity(hi, o)));
    }
    paint
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Separable box blur (3 passes ≈ Gaussian) on a sub-rectangle of a mask.
fn blur_mask(mask: &mut Mask, rect: (i32, i32, i32, i32), radius: f32) {
    let r = radius.round() as i32;
    if r < 1 {
        return;
    }
    let (w, h) = (mask.width() as i32, mask.height() as i32);
    let (x0, y0) = (rect.0.max(0), rect.1.max(0));
    let (x1, y1) = (rect.2.min(w), rect.3.min(h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let data = mask.data_mut();
    let mut tmp: Vec<u32> = Vec::with_capacity((x1 - x0).max(y1 - y0) as usize);
    let br = (r / 3).max(1);
    for _pass in 0..3 {
        // horizontal
        for y in y0..y1 {
            let row = (y * w) as usize;
            tmp.clear();
            tmp.extend((x0..x1).map(|x| data[row + x as usize] as u32));
            let n = tmp.len() as i32;
            let mut acc: u32 = 0;
            for k in -br..=br {
                acc += tmp[k.clamp(0, n - 1) as usize];
            }
            let div = (2 * br + 1) as u32;
            for i in 0..n {
                data[row + (x0 + i) as usize] = (acc / div) as u8;
                let add = (i + br + 1).clamp(0, n - 1) as usize;
                let sub = (i - br).clamp(0, n - 1) as usize;
                acc = acc + tmp[add] - tmp[sub];
            }
        }
        // vertical
        for x in x0..x1 {
            tmp.clear();
            tmp.extend((y0..y1).map(|y| data[(y * w + x) as usize] as u32));
            let n = tmp.len() as i32;
            let mut acc: u32 = 0;
            for k in -br..=br {
                acc += tmp[k.clamp(0, n - 1) as usize];
            }
            let div = (2 * br + 1) as u32;
            for i in 0..n {
                data[((y0 + i) * w + x) as usize] = (acc / div) as u8;
                let add = (i + br + 1).clamp(0, n - 1) as usize;
                let sub = (i - br).clamp(0, n - 1) as usize;
                acc = acc + tmp[add] - tmp[sub];
            }
        }
    }
}

/// Visible clusters of a word as one path (respecting typewriter / per-char reveal).
fn visible_path(pw: &PlacedWord, an: &WordAnim, style: &StyleSpec) -> Option<Path> {
    if an.reveal >= 1.0 && style.animation.enter != Enter::PerChar {
        return pw.word.path.clone();
    }
    let n = pw.word.clusters.len();
    let shown = (an.reveal * n as f32).ceil() as usize;
    let mut pb = PathBuilder::new();
    for c in pw.word.clusters.iter().take(shown) {
        if let Some(p) = &c.path {
            pb.push_path(p);
        }
    }
    pb.finish()
}

/// Bounding box of a path after transform, as integer rect expanded by `pad`.
fn tbounds(p: &Path, t: Transform, pad: f32) -> Option<(i32, i32, i32, i32)> {
    let b = p.clone().transform(t)?.bounds();
    Some((
        (b.left() - pad).floor() as i32,
        (b.top() - pad).floor() as i32,
        (b.right() + pad).ceil() as i32,
        (b.bottom() + pad).ceil() as i32,
    ))
}

fn union(a: Option<(i32, i32, i32, i32)>, b: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    match a {
        None => b,
        Some(a) => (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
    }
}

/// Paint one caption at time `t`. Returns the dirty rect (x0,y0,x1,y1) or None if nothing was drawn.
pub fn draw_cue(
    pm: &mut Pixmap,
    style: &StyleSpec,
    cue: &CueLayout,
    t: f64,
    overrides: &[WordOverride],
) -> Option<(i32, i32, i32, i32)> {
    if t < cue.start || t >= cue.end || cue.words.is_empty() {
        return None;
    }
    let px = cue.px;
    let rot = if style.position.rotate.abs() > 0.01 {
        Transform::from_rotate_at(style.position.rotate, cue.center.0, cue.center.1)
    } else {
        Transform::identity()
    };
    // animation state per word
    let states: Vec<(usize, WordAnim)> = cue
        .words
        .iter()
        .enumerate()
        .map(|(k, pw)| {
            let next = cue
                .words
                .iter()
                .filter(|o| o.word.index > pw.word.index)
                .map(|o| o.word.start)
                .fold(cue.end, f64::min);
            let mut an = word_anim(style, cue, pw, next, t);
            let ov = overrides.iter().find(|o| o.index == pw.word.index);
            if let Some(o) = ov {
                if let Some(s) = o.scale {
                    an.scale *= s;
                }
                if o.hidden == Some(true) {
                    an.opacity = 0.0;
                }
            }
            (k, an)
        })
        .collect();
    let states: Vec<(usize, WordAnim, Transform, Option<Path>)> = reflow_scaled(cue, states)
        .into_iter()
        .map(|(k, an)| {
            let pw = &cue.words[k];
            let tr = word_transform(pw, &an, px, rot);
            let path = if an.opacity > 0.003 {
                visible_path(pw, &an, style)
            } else {
                None
            };
            (k, an, tr, path)
        })
        .collect();
    if states.iter().all(|s| s.3.is_none()) {
        return None;
    }
    let mut dirty: Option<(i32, i32, i32, i32)> = None;
    let max_op = states.iter().map(|s| s.1.opacity).fold(0.0, f32::max);

    // 1. line plates
    if let Some(pl) = &style.line_plate {
        for (li, &(x0, x1, base)) in cue.lines.iter().enumerate() {
            let vis: Vec<&(usize, WordAnim, Transform, Option<Path>)> = states
                .iter()
                .filter(|s| cue.words[s.0].line == li && s.3.is_some())
                .collect();
            if vis.is_empty() {
                continue;
            }
            let (mut lx0, mut lx1) = (x1, x0);
            if style.display == Display::Cue {
                lx0 = x0;
                lx1 = x1;
            } else {
                for s in &vis {
                    let pw = &cue.words[s.0];
                    lx0 = lx0.min(pw.x);
                    lx1 = lx1.max(pw.x + pw.word.width);
                }
            }
            let op = vis.iter().map(|s| s.1.opacity).fold(0.0, f32::max);
            let (pxp, pyp) = (pl.pad_x * px, pl.pad_y * px);
            let top = base - 0.82 * px - pyp;
            let h = 1.08 * px + 2.0 * pyp;
            if let Some(r) = rounded_rect(lx0 - pxp, top, lx1 - lx0 + 2.0 * pxp, h, pl.radius * px)
            {
                pm.fill_path(&r, &solid(pl.color, op), FillRule::Winding, rot, None);
                if let Some(b) = tbounds(&r, rot, 2.0) {
                    dirty = Some(union(dirty, b));
                }
            }
        }
    }

    // 2./3. glow & shadow through blurred masks
    let blur_layer = |pm: &mut Pixmap,
                      color: Rgba,
                      radius_px: f32,
                      offset: (f32, f32),
                      times: u8,
                      dirty: &mut Option<(i32, i32, i32, i32)>| {
        let Some(mut mask) = Mask::new(pm.width(), pm.height()) else {
            return;
        };
        let mut rect: Option<(i32, i32, i32, i32)> = None;
        for (_, an, tr, path) in &states {
            if let Some(p) = path {
                let t2 = tr.post_translate(offset.0, offset.1);
                mask.fill_path(p, FillRule::Winding, true, t2);
                if let Some(s) = &style.stroke {
                    let st = Stroke {
                        width: s.width * px * 2.0 / an.scale.max(0.01),
                        line_join: LineJoin::Round,
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };
                    if let Some(sp) = p.stroke(&st, 1.0) {
                        mask.fill_path(&sp, FillRule::Winding, true, t2);
                    }
                }
                if let Some(b) = tbounds(p, t2, radius_px * 2.0 + s_pad(style, px)) {
                    rect = Some(union(rect, b));
                }
            }
        }
        let Some(r) = rect else { return };
        blur_mask(&mut mask, r, radius_px);
        let fr = Rect::from_ltrb(
            r.0.max(0) as f32,
            r.1.max(0) as f32,
            (r.2.min(pm.width() as i32)) as f32,
            (r.3.min(pm.height() as i32)) as f32,
        );
        if let Some(fr) = fr {
            for _ in 0..times.max(1) {
                pm.fill_rect(
                    fr,
                    &solid(color, max_op),
                    Transform::identity(),
                    Some(&mask),
                );
            }
            *dirty = Some(union(*dirty, r));
        }
    };
    if let Some(g) = &style.glow {
        blur_layer(
            pm,
            g.color,
            g.radius * px,
            (0.0, 0.0),
            g.strength,
            &mut dirty,
        );
    }
    if let Some(s) = &style.shadow {
        if s.blur * px >= 1.0 {
            blur_layer(
                pm,
                s.color,
                s.blur * px,
                (s.dx * px, s.dy * px),
                1,
                &mut dirty,
            );
        } else {
            for (_, an, tr, path) in &states {
                if let Some(p) = path {
                    let t2 = tr.post_translate(s.dx * px, s.dy * px);
                    if let Some(st) = &style.stroke {
                        let sk = Stroke {
                            width: st.width * px * 2.0 / an.scale.max(0.01),
                            line_join: LineJoin::Round,
                            ..Stroke::default()
                        };
                        pm.stroke_path(p, &solid(s.color, an.opacity), &sk, t2, None);
                    }
                    pm.fill_path(p, &solid(s.color, an.opacity), FillRule::Winding, t2, None);
                    if let Some(b) = tbounds(p, t2, s_pad(style, px)) {
                        dirty = Some(union(dirty, b));
                    }
                }
            }
        }
    }

    // 4. active-word plate (pill)
    if let Some(pl) = &style.active.plate {
        for (k, an, tr, path) in &states {
            if an.active && path.is_some() {
                let pw = &cue.words[*k];
                let (pxp, pyp) = (pl.pad_x * px, pl.pad_y * px);
                let r = rounded_rect(
                    -pxp,
                    -0.80 * px - pyp,
                    pw.word.width + 2.0 * pxp,
                    1.04 * px + 2.0 * pyp,
                    pl.radius * px,
                );
                if let Some(r) = r {
                    pm.fill_path(
                        &r,
                        &solid(pl.color, an.opacity),
                        FillRule::Winding,
                        *tr,
                        None,
                    );
                    if let Some(b) = tbounds(&r, *tr, 2.0) {
                        dirty = Some(union(dirty, b));
                    }
                }
            }
        }
    }

    // 5. stroke, 6. fill, 7. underline
    for (k, an, tr, path) in &states {
        let Some(p) = path else { continue };
        let pw = &cue.words[*k];
        let line =
            cue.lines
                .get(pw.line)
                .copied()
                .unwrap_or((pw.x, pw.x + pw.word.width, pw.baseline));
        if let Some(s) = &style.stroke {
            let sk = Stroke {
                width: s.width * px * 2.0,
                line_join: LineJoin::Round,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            pm.stroke_path(p, &solid(s.color, an.opacity), &sk, *tr, None);
        }
        let ov = overrides.iter().find(|o| o.index == pw.word.index);
        let per_char = matches!(
            &style.fill,
            Fill::Spectrum {
                by: SpectrumBy::Char,
                ..
            }
        );
        if style.animation.enter == Enter::PerChar || per_char {
            // per-cluster painting: staggered rise for PerChar, colour cycling for char spectrum
            let n = pw.word.clusters.len();
            for (ci, c) in pw.word.clusters.iter().enumerate() {
                let Some(cp) = &c.path else { continue };
                let (mut op, mut dy) = (an.opacity, 0.0);
                if style.animation.enter == Enter::PerChar {
                    let local = an.since
                        - ci as f32 * 0.035
                        - if style.display == Display::Cue {
                            (pw.word.index - cue.words[0].word.index) as f32 * 0.035 * n as f32
                        } else {
                            0.0
                        };
                    let q = ease_out(local / style.animation.duration.max(0.05));
                    op *= q;
                    dy = (1.0 - q) * 0.35 * px;
                }
                if op <= 0.003 {
                    continue;
                }
                let mut paint =
                    fill_paint(style, pw, line, &WordAnim { opacity: op, ..*an }, ov, px);
                if let (
                    Fill::Spectrum {
                        colors,
                        by: SpectrumBy::Char,
                    },
                    false,
                    None,
                ) = (
                    &style.fill,
                    an.active && style.active.color.is_some(),
                    ov.and_then(|o| o.color),
                ) {
                    paint = solid(colors[(pw.word.index * 3 + ci) % colors.len()], op);
                }
                pm.fill_path(
                    cp,
                    &paint,
                    FillRule::Winding,
                    tr.pre_translate(0.0, dy),
                    None,
                );
            }
        } else {
            let paint = fill_paint(style, pw, line, an, ov, px);
            pm.fill_path(p, &paint, FillRule::Winding, *tr, None);
        }
        if an.active {
            if let Some(u) = style.active.underline {
                if let Some(r) = rounded_rect(0.0, 0.16 * px, pw.word.width, 0.09 * px, 0.045 * px)
                {
                    pm.fill_path(&r, &solid(u, an.opacity), FillRule::Winding, *tr, None);
                }
            }
        }
        if let Some(b) = tbounds(p, *tr, s_pad(style, px) + 0.3 * px) {
            dirty = Some(union(dirty, b));
        }
    }
    dirty
}

fn s_pad(style: &StyleSpec, px: f32) -> f32 {
    style
        .stroke
        .as_ref()
        .map(|s| s.width * px * 2.0)
        .unwrap_or(0.0)
        + 2.0
}

/// Small "Made with …" mark, bottom-right inside the safe area.
pub fn draw_watermark(pm: &mut Pixmap, chain: &[crate::fonts::LoadedFont]) {
    let short = pm.width().min(pm.height()) as f32;
    let px = 0.026 * short;
    let text = format!("Made with {}", vaakya_core::config::PRODUCT_NAME);
    let (_, path, width, _, _) = crate::layout::shape_word(chain, &text, px, 0.0);
    if let Some(p) = path {
        let x = pm.width() as f32 - width - 0.04 * short;
        let y = pm.height() as f32 - 0.05 * short;
        let t = Transform::from_translate(x, y);
        let sk = Stroke {
            width: px * 0.12,
            ..Stroke::default()
        };
        pm.stroke_path(&p, &solid(Rgba::BLACK, 0.5), &sk, t, None);
        pm.fill_path(&p, &solid(Rgba::WHITE, 0.8), FillRule::Winding, t, None);
    }
}
