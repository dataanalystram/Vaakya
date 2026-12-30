//! Vaakya caption style engine.
//!
//! * `spec` — the style spec (JSON) every surface shares.
//! * `presets` — 70+ original built-in styles in nine groups.
//! * `fonts` — the curated OFL/Apache font pack: manifest, lookup, per-script fallback, coverage, search.
//! * `layout` — HarfBuzz-rules shaping (rustybuzz) into vector paths, line placement, safe zones, auto-fit.
//! * `raster` — frame painter (tiny-skia): gradients, spectrum, duotone, stroke, shadow, glow, plates,
//!   active-word highlight and the entrance / word animations.
//! * `video` — ffmpeg pipeline: burn-in MP4, captions-only on colour, alpha MOV/WebM, plan limits, Auto Trim.
//! * `ass` — styled ASS export. SRT/VTT come from `vaakya_core::export`.

pub mod ass;
pub mod behind;
pub mod color;
pub mod fonts;
pub mod layout;
pub mod media;
pub mod presets;
pub mod raster;
pub mod spec;
pub mod timeline;
pub mod video;

pub use color::Rgba;
pub use fonts::{FontDb, Script};
pub use spec::{Group, StyleSpec};
pub use video::{render, Aspect, Entitlements, Output, RenderReport, RenderRequest};

use serde::Serialize;

/// Gallery entry for the UI (`GET /v1/styles`).
#[derive(Debug, Clone, Serialize)]
pub struct StyleCard {
    pub id: String,
    pub name: String,
    pub group: Group,
    pub group_label: &'static str,
    pub description: String,
    pub tags: Vec<String>,
    pub font: String,
    pub spec: StyleSpec,
}

pub fn style_cards(q: &str) -> Vec<StyleCard> {
    presets::search(q)
        .into_iter()
        .map(|s| StyleCard {
            id: s.id.clone(),
            name: s.name.clone(),
            group: s.group,
            group_label: s.group.label(),
            description: s.description.clone(),
            tags: s.tags.clone(),
            font: s.font.family.clone(),
            spec: s,
        })
        .collect()
}
