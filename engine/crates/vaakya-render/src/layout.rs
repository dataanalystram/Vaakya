//! Text layout: shape each word with HarfBuzz rules (rustybuzz; correct Indic conjuncts and Arabic joining),
//! turn glyph outlines into vector paths once per caption, and place words on lines inside the safe area.
//! Per-frame work in `raster` only transforms and paints these paths.

use crate::fonts::{FontDb, LoadedFont};
use crate::spec::{Display, StyleSpec};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};
use tiny_skia::{Path, PathBuilder};
use vaakya_core::segment::Cue;
use vaakya_core::Word;

/// One grapheme cluster (≈ one visible character / Indic syllable) of a word, in word-local space
/// (x from 0 at the word's left edge, y = 0 on the baseline, y down).
#[derive(Debug, Clone)]
pub struct Cluster {
    pub path: Option<Path>,
    pub x0: f32,
    pub x1: f32,
}

#[derive(Debug, Clone)]
pub struct ShapedWord {
    /// Index into the caption's word list (global index of the job's words).
    pub index: usize,
    pub text: String,
    pub font_family: String,
    pub clusters: Vec<Cluster>,
    /// Whole word path (union of cluster paths).
    pub path: Option<Path>,
    pub width: f32,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone)]
pub struct PlacedWord {
    pub word: ShapedWord,
    /// Left edge and baseline in frame pixels.
    pub x: f32,
    pub baseline: f32,
    /// Position of this word on its line (0-based) and the line index.
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct CueLayout {
    pub start: f64,
    pub end: f64,
    pub words: Vec<PlacedWord>,
    /// Per line: (left x, right x, baseline).
    pub lines: Vec<(f32, f32, f32)>,
    /// Font size in px after auto-fit.
    pub px: f32,
    /// Block centre (rotation pivot).
    pub center: (f32, f32),
    /// True if any word fell back to a font without full coverage (tofu risk).
    pub tofu: bool,
}

struct PathSink {
    pb: PathBuilder,
    ox: f32,
    oy: f32,
    s: f32,
}

impl OutlineBuilder for PathSink {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(self.ox + x * self.s, self.oy - y * self.s);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.pb.line_to(self.ox + x * self.s, self.oy - y * self.s);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.pb.quad_to(
            self.ox + x1 * self.s,
            self.oy - y1 * self.s,
            self.ox + x * self.s,
            self.oy - y * self.s,
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.pb.cubic_to(
            self.ox + x1 * self.s,
            self.oy - y1 * self.s,
            self.ox + x2 * self.s,
            self.oy - y2 * self.s,
            self.ox + x * self.s,
            self.oy - y * self.s,
        );
    }
    fn close(&mut self) {
        self.pb.close();
    }
}

/// Shape one word at `px` with the first font in `chain` that covers it.
pub fn shape_word(
    chain: &[LoadedFont],
    text: &str,
    px: f32,
    letter_spacing_em: f32,
) -> (Vec<Cluster>, Option<Path>, f32, String, bool) {
    let (font, tofu) = match FontDb::pick(chain, text) {
        Some(f) => (f, false),
        None => match chain.first() {
            Some(f) => (f, true),
            None => return (vec![], None, 0.0, String::new(), true),
        },
    };
    let Some(face) = font.face() else {
        return (vec![], None, 0.0, font.family.clone(), true);
    };
    let s = px / face.units_per_em() as f32;
    let mut buf = rustybuzz::UnicodeBuffer::new();
    buf.push_str(text);
    buf.guess_segment_properties();
    let out = rustybuzz::shape(&face, &[], buf);
    let infos = out.glyph_infos();
    let poss = out.glyph_positions();
    let ls = letter_spacing_em * px;
    let mut pen = 0.0f32;
    let mut clusters: Vec<Cluster> = vec![];
    let mut whole = PathBuilder::new();
    let mut cur_cluster: Option<u32> = None;
    let mut cur = PathBuilder::new();
    let mut cur_x0 = 0.0f32;
    for (i, (inf, pos)) in infos.iter().zip(poss.iter()).enumerate() {
        if cur_cluster != Some(inf.cluster) {
            if cur_cluster.is_some() {
                let p = std::mem::replace(&mut cur, PathBuilder::new()).finish();
                clusters.push(Cluster {
                    path: p,
                    x0: cur_x0,
                    x1: pen,
                });
                pen += ls;
            }
            cur_cluster = Some(inf.cluster);
            cur_x0 = pen;
        }
        let gx = pen + pos.x_offset as f32 * s;
        let gy = -(pos.y_offset as f32) * s;
        let mut sink = PathSink {
            pb: PathBuilder::new(),
            ox: gx,
            oy: gy,
            s,
        };
        face.outline_glyph(GlyphId(inf.glyph_id as u16), &mut sink);
        if let Some(p) = sink.pb.finish() {
            cur.push_path(&p);
            whole.push_path(&p);
        }
        pen += pos.x_advance as f32 * s;
        if i + 1 == infos.len() {
            let p = std::mem::replace(&mut cur, PathBuilder::new()).finish();
            clusters.push(Cluster {
                path: p,
                x0: cur_x0,
                x1: pen,
            });
        }
    }
    (clusters, whole.finish(), pen, font.family.clone(), tofu)
}

fn space_width(chain: &[LoadedFont], px: f32) -> f32 {
    chain
        .first()
        .and_then(|f| {
            let face = f.face()?;
            let g = face.glyph_index(' ')?;
            Some(face.glyph_hor_advance(g)? as f32 * px / face.units_per_em() as f32)
        })
        .unwrap_or(px * 0.28)
}

/// Frame geometry and safe area.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
}

impl Frame {
    pub fn short_side(&self) -> f32 {
        self.width.min(self.height) as f32
    }
    pub fn vertical(&self) -> bool {
        self.height > self.width
    }
}

/// Split a cue's words into lines (uses the segmenter's line breaks, then re-wraps by pixel width).
fn line_groups(cue: &Cue, style: &StyleSpec) -> Vec<Vec<usize>> {
    let idx: Vec<usize> = (cue.first_word..=cue.last_word).collect();
    if style.display == Display::SingleWord {
        return idx.into_iter().map(|i| vec![i]).collect();
    }
    let mut groups = vec![];
    let mut k = 0;
    for (li, l) in cue.lines.iter().enumerate() {
        let n = l.split_whitespace().count();
        let end = if li + 1 == cue.lines.len() {
            idx.len()
        } else {
            (k + n).min(idx.len())
        };
        if k < end {
            groups.push(idx[k..end].to_vec());
        }
        k = end;
    }
    if groups.is_empty() && !idx.is_empty() {
        groups.push(idx);
    }
    groups
}

/// Lay out one cue. In SingleWord display each word gets its own centred line (only one shows at a time).
pub fn layout_cue(
    cue: &Cue,
    words: &[Word],
    style: &StyleSpec,
    chain: &[LoadedFont],
    frame: Frame,
) -> CueLayout {
    let mut px = style.font.size * frame.short_side();
    let max_w = {
        let mut m = style.position.max_width;
        if style.position.safe_zone && frame.vertical() {
            m = m.min(0.80);
        }
        m * frame.width as f32
    };
    let groups = line_groups(cue, style);
    let mut shaped: Vec<Vec<ShapedWord>>;
    let mut fit_pass = 0;
    loop {
        let sp = space_width(chain, px) + style.word_spacing * px;
        shaped = groups
            .iter()
            .map(|g| {
                g.iter()
                    .filter_map(|&i| words.get(i).map(|w| (i, w)))
                    .map(|(i, w)| {
                        let text = style.case.apply(w.text.trim());
                        let (clusters, path, width, fam, _t) =
                            shape_word(chain, &text, px, style.letter_spacing);
                        ShapedWord {
                            index: i,
                            text,
                            font_family: fam,
                            clusters,
                            path,
                            width,
                            start: w.start,
                            end: w.end,
                        }
                    })
                    .collect()
            })
            .collect();
        let widest = shaped
            .iter()
            .map(|l| l.iter().map(|w| w.width).sum::<f32>() + sp * l.len().saturating_sub(1) as f32)
            .fold(0.0f32, f32::max);
        // Auto-fit: shrink (never grow) until the widest line fits; two passes are enough.
        if widest > max_w && fit_pass < 2 && widest > 0.0 {
            px *= (max_w / widest) * 0.98;
            fit_pass += 1;
            continue;
        }
        break;
    }
    let sp = space_width(chain, px) + style.word_spacing * px;
    let lh = px * style.line_height;
    let n_lines = if style.display == Display::SingleWord {
        1
    } else {
        shaped.len().max(1)
    };
    let block_h = lh * n_lines as f32;
    let h = frame.height as f32;
    let (lo, hi) = if style.position.safe_zone {
        if frame.vertical() {
            (0.10 * h, 0.80 * h)
        } else {
            (0.06 * h, 0.92 * h)
        }
    } else {
        (0.02 * h, 0.98 * h)
    };
    let mut cy = style.position.y * h;
    cy = cy.clamp(
        lo + block_h / 2.0,
        (hi - block_h / 2.0).max(lo + block_h / 2.0),
    );
    let cx = style.position.x * frame.width as f32;
    let top = cy - block_h / 2.0;
    // Baseline sits ~0.78 of the line box down (cap height + descender room).
    let base0 = top + lh * 0.5 + px * 0.33;
    let mut placed = vec![];
    let mut lines = vec![];
    let tofu = shaped
        .iter()
        .flatten()
        .any(|w| FontDb::pick(chain, &w.text).is_none());
    for (li, line) in shaped.into_iter().enumerate() {
        let lw: f32 =
            line.iter().map(|w| w.width).sum::<f32>() + sp * line.len().saturating_sub(1) as f32;
        let baseline = if style.display == Display::SingleWord {
            base0
        } else {
            base0 + li as f32 * lh
        };
        let rtl = line
            .first()
            .map(|w| crate::fonts::Script::detect(&w.text) == crate::fonts::Script::Arabic)
            .unwrap_or(false);
        let mut x = cx - lw / 2.0;
        lines.push((x, x + lw, baseline));
        let order: Vec<ShapedWord> = if rtl {
            line.into_iter().rev().collect()
        } else {
            line
        };
        for w in order {
            let ww = w.width;
            let x_here = if style.display == Display::SingleWord {
                cx - ww / 2.0
            } else {
                x
            };
            placed.push(PlacedWord {
                word: w,
                x: x_here,
                baseline,
                line: li,
            });
            x += ww + sp;
        }
    }
    placed.sort_by_key(|p| p.word.index);
    CueLayout {
        start: cue.start,
        end: cue.end,
        words: placed,
        lines,
        px,
        center: (cx, cy),
        tofu,
    }
}
