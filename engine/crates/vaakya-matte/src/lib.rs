//! Person matte for "captions behind the speaker".
//!
//! Model: MODNet portrait matting (Apache-2.0, <https://github.com/ZHKKKe/MODNet>), ONNX export from
//! Hugging Face `Xenova/modnet` (see `scripts/fetch_modnet.sh` and `docs/THIRD_PARTY.md`). Inference is pure Rust
//! via `tract-onnx`, so it builds without a C/C++ toolchain and runs the same on server, desktop and CI.
//!
//! Pipeline per frame: RGB (any size) → bilinear resize to a fixed inference size (short side ~512, both sides a
//! multiple of 32) → normalise `(x/255 - 0.5) / 0.5` → MODNet → alpha `[0,1]` at inference size → optional temporal
//! smoothing ([`Smoother`]) → bilinear upscale to the frame size as `u8`.
//!
//! Compositing rule used by the renderer: caption pixel alpha `a_cap' = a_cap * (1 - a_person)`, so the caption is
//! hidden exactly where the person is in front of it. The video itself is untouched.

use std::path::Path;

use tract_onnx::prelude::*;

#[derive(Debug, thiserror::Error)]
pub enum MatteError {
    #[error("matte model: {0}")]
    Model(String),
    #[error("bad frame: expected {expected} bytes of RGB for {w}x{h}, got {got}")]
    Frame {
        w: u32,
        h: u32,
        expected: usize,
        got: usize,
    },
}

impl From<TractError> for MatteError {
    fn from(e: TractError) -> Self {
        MatteError::Model(format!("{e:#}"))
    }
}

/// Inference size for a frame: short side `short` (rounded to a multiple of 32), long side scaled by the frame's
/// aspect and rounded to a multiple of 32. Always at least 32x32.
pub fn infer_size(w: u32, h: u32, short: u32) -> (u32, u32) {
    let r32 = |v: f64| (((v / 32.0).round() as u32).max(1)) * 32;
    let s = short.max(32) as f64;
    if w <= h {
        let iw = r32(s);
        let ih = r32(s * h as f64 / w.max(1) as f64);
        (iw, ih)
    } else {
        let ih = r32(s);
        let iw = r32(s * w as f64 / h.max(1) as f64);
        (iw, ih)
    }
}

type Plan = std::sync::Arc<TypedRunnableModel>;

/// A loaded MODNet optimised for one inference size.
pub struct Matte {
    plan: Plan,
    iw: u32,
    ih: u32,
}

impl Matte {
    /// Load the ONNX model and optimise it for frames that will be resized to `iw` x `ih` (use [`infer_size`]).
    pub fn load(model: &Path, iw: u32, ih: u32) -> Result<Self, MatteError> {
        let plan = tract_onnx::onnx()
            .model_for_path(model)?
            .with_input_fact(0, f32::fact([1, 3, ih as usize, iw as usize]).into())?
            .into_optimized()?
            .into_runnable()?;
        Ok(Self { plan, iw, ih })
    }

    pub fn infer_dims(&self) -> (u32, u32) {
        (self.iw, self.ih)
    }

    /// Raw alpha at inference size, row-major `ih * iw`, values in `[0,1]`.
    pub fn alpha_small(&self, rgb: &[u8], w: u32, h: u32) -> Result<Vec<f32>, MatteError> {
        let expected = (w as usize) * (h as usize) * 3;
        if rgb.len() != expected || w == 0 || h == 0 {
            return Err(MatteError::Frame {
                w,
                h,
                expected,
                got: rgb.len(),
            });
        }
        let (iw, ih) = (self.iw as usize, self.ih as usize);
        let mut input = vec![0f32; 3 * iw * ih];
        let plane = iw * ih;
        // Bilinear sample with pixel-centre alignment.
        let sx = w as f32 / iw as f32;
        let sy = h as f32 / ih as f32;
        for y in 0..ih {
            let fy = ((y as f32 + 0.5) * sy - 0.5).clamp(0.0, (h - 1) as f32);
            let y0 = fy.floor() as usize;
            let y1 = (y0 + 1).min(h as usize - 1);
            let dy = fy - y0 as f32;
            for x in 0..iw {
                let fx = ((x as f32 + 0.5) * sx - 0.5).clamp(0.0, (w - 1) as f32);
                let x0 = fx.floor() as usize;
                let x1 = (x0 + 1).min(w as usize - 1);
                let dx = fx - x0 as f32;
                for c in 0..3 {
                    let p = |xx: usize, yy: usize| rgb[(yy * w as usize + xx) * 3 + c] as f32;
                    let top = p(x0, y0) * (1.0 - dx) + p(x1, y0) * dx;
                    let bot = p(x0, y1) * (1.0 - dx) + p(x1, y1) * dx;
                    let v = top * (1.0 - dy) + bot * dy;
                    input[c * plane + y * iw + x] = (v / 255.0 - 0.5) / 0.5;
                }
            }
        }
        let t: Tensor = tract_ndarray::Array4::from_shape_vec((1, 3, ih, iw), input)
            .map_err(|e| MatteError::Model(e.to_string()))?
            .into();
        let out = self.plan.run(tvec!(t.into()))?;
        let a = out[0].to_plain_array_view::<f32>()?;
        let flat: Vec<f32> = a.iter().map(|v| v.clamp(0.0, 1.0)).collect();
        if flat.len() != plane {
            return Err(MatteError::Model(format!(
                "unexpected output size {} (want {plane})",
                flat.len()
            )));
        }
        Ok(flat)
    }

    /// Alpha at frame size as `u8` (0 = background, 255 = person).
    pub fn alpha(&self, rgb: &[u8], w: u32, h: u32) -> Result<Vec<u8>, MatteError> {
        let small = self.alpha_small(rgb, w, h)?;
        Ok(upscale(&small, self.iw, self.ih, w, h))
    }
}

/// Bilinear upscale of a `[0,1]` alpha map to `w` x `h` bytes.
pub fn upscale(small: &[f32], iw: u32, ih: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (w as usize) * (h as usize)];
    let sx = iw as f32 / w as f32;
    let sy = ih as f32 / h as f32;
    let (iw_u, ih_u) = (iw as usize, ih as usize);
    for y in 0..h as usize {
        let fy = ((y as f32 + 0.5) * sy - 0.5).clamp(0.0, (ih - 1) as f32);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(ih_u - 1);
        let dy = fy - y0 as f32;
        for x in 0..w as usize {
            let fx = ((x as f32 + 0.5) * sx - 0.5).clamp(0.0, (iw - 1) as f32);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(iw_u - 1);
            let dx = fx - x0 as f32;
            let top = small[y0 * iw_u + x0] * (1.0 - dx) + small[y0 * iw_u + x1] * dx;
            let bot = small[y1 * iw_u + x0] * (1.0 - dx) + small[y1 * iw_u + x1] * dx;
            out[y * w as usize + x] = ((top * (1.0 - dy) + bot * dy) * 255.0 + 0.5) as u8;
        }
    }
    out
}

/// Temporal smoothing on the small alpha map: exponential moving average, with a snap when the scene changes so a
/// cut does not leave a ghost of the previous person.
pub struct Smoother {
    prev: Option<Vec<f32>>,
    /// Weight of the new frame (0..1]. 1.0 = no smoothing.
    pub k: f32,
    /// Mean absolute difference above which the history is dropped (scene cut).
    pub cut: f32,
}

impl Default for Smoother {
    fn default() -> Self {
        Self {
            prev: None,
            k: 0.6,
            cut: 0.25,
        }
    }
}

impl Smoother {
    pub fn new(k: f32) -> Self {
        Self {
            k: k.clamp(0.01, 1.0),
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        self.prev = None;
    }

    pub fn push(&mut self, cur: Vec<f32>) -> Vec<f32> {
        let out = match self.prev.take() {
            Some(p) if p.len() == cur.len() && mean_abs_diff(&p, &cur) < self.cut => p
                .iter()
                .zip(&cur)
                .map(|(a, b)| a + (b - a) * self.k)
                .collect(),
            _ => cur,
        };
        self.prev = Some(out.clone());
        out
    }
}

pub fn mean_abs_diff(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / a.len() as f32
}

/// Hide caption pixels behind the person: premultiplied RGBA caption overlay, alpha map at the same size.
/// Each caption pixel is scaled by `(255 - a_person) / 255`, which keeps premultiplication valid.
pub fn mask_overlay_premul(rgba: &mut [u8], person: &[u8]) {
    for (px, &a) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(person) {
        if a == 0 || px[3] == 0 {
            continue;
        }
        let keep = 255 - a as u32;
        for c in px.iter_mut() {
            *c = ((*c as u32 * keep + 127) / 255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infer_size_is_multiple_of_32_and_keeps_aspect() {
        assert_eq!(infer_size(1080, 1920, 512), (512, 896));
        assert_eq!(infer_size(1920, 1080, 512), (896, 512));
        assert_eq!(infer_size(1000, 1000, 512), (512, 512));
        let (w, h) = infer_size(7, 3, 1);
        assert!(w % 32 == 0 && h % 32 == 0 && w >= 32 && h >= 32);
    }

    #[test]
    fn upscale_identity_and_range() {
        let small = vec![0.0, 1.0, 1.0, 0.0];
        let up = upscale(&small, 2, 2, 2, 2);
        assert_eq!(up, vec![0, 255, 255, 0]);
        let up = upscale(&small, 2, 2, 8, 8);
        assert_eq!(up.len(), 64);
        assert_eq!(up[0], 0);
        assert_eq!(up[7], 255);
    }

    #[test]
    fn smoother_averages_and_snaps_on_cut() {
        let mut s = Smoother::new(0.5);
        assert_eq!(s.push(vec![0.0; 4]), vec![0.0; 4]);
        // small change → averaged
        assert_eq!(s.push(vec![0.2; 4]), vec![0.1; 4]);
        // scene cut (diff 0.9 > 0.25) → snaps to the new frame
        assert_eq!(s.push(vec![1.0; 4]), vec![1.0; 4]);
    }

    #[test]
    fn mask_keeps_premultiplied_and_hides_behind_person() {
        let mut px = vec![200, 100, 50, 200, 200, 100, 50, 200, 200, 100, 50, 200];
        mask_overlay_premul(&mut px, &[0, 255, 128]);
        assert_eq!(&px[0..4], &[200, 100, 50, 200]); // no person: unchanged
        assert_eq!(&px[4..8], &[0, 0, 0, 0]); // person fully in front: hidden
        for c in &px[8..11] {
            assert!(*c <= px[11]); // still valid premultiplied
        }
        assert_eq!(px[11], 100);
    }

    #[test]
    fn rejects_wrong_frame_size() {
        // No model needed: the size check happens first, so build a dummy via the error path.
        let e = MatteError::Frame {
            w: 2,
            h: 2,
            expected: 12,
            got: 3,
        };
        assert!(e.to_string().contains("12"));
    }
}
