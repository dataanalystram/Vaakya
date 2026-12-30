//! Model-gated proof on real CC0 portrait photos (Wikimedia Commons; list in reports/behind_speaker/README.md).
//! Run: VAAKYA_MATTE_MODEL=/path/model.onnx VAAKYA_MATTE_PHOTOS=/path/photos VAAKYA_MATTE_OUT=/path/out \
//!      cargo test --release -p vaakya-matte --test real_photos -- --nocapture
//! Skips (passes) when VAAKYA_MATTE_MODEL is unset so CI without the model stays green.

use std::path::PathBuf;
use std::time::Instant;

use vaakya_matte::{infer_size, mask_overlay_premul, mean_abs_diff, upscale, Matte, Smoother};

fn env_path(k: &str) -> Option<PathBuf> {
    std::env::var_os(k)
        .map(PathBuf::from)
        .filter(|p| p.exists())
}

fn region_mean(a: &[u8], w: u32, h: u32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let (xa, xb) = ((x0 * w as f32) as u32, (x1 * w as f32) as u32);
    let (ya, yb) = ((y0 * h as f32) as u32, (y1 * h as f32) as u32);
    let mut s = 0u64;
    let mut n = 0u64;
    for y in ya..yb {
        for x in xa..xb {
            s += a[(y * w + x) as usize] as u64;
            n += 1;
        }
    }
    s as f32 / n.max(1) as f32 / 255.0
}

#[test]
fn matte_real_photos() {
    let Some(model) = env_path("VAAKYA_MATTE_MODEL") else {
        eprintln!("skip: VAAKYA_MATTE_MODEL not set");
        return;
    };
    let photos = env_path("VAAKYA_MATTE_PHOTOS").expect("VAAKYA_MATTE_PHOTOS");
    let out = std::env::var_os("VAAKYA_MATTE_OUT").map(PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
    }
    let mut files: Vec<_> = std::fs::read_dir(&photos)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "jpg" || e == "png"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no photos in {photos:?}");

    let mut models: std::collections::HashMap<(u32, u32), Matte> = Default::default();
    let mut pass = 0;
    for f in &files {
        let img = image::open(f).unwrap().to_rgb8();
        // Work at a 720-short-side frame like a real export preview.
        let img = image::imageops::resize(
            &img,
            if img.width() <= img.height() {
                720
            } else {
                720 * img.width() / img.height()
            },
            if img.width() <= img.height() {
                720 * img.height() / img.width()
            } else {
                720
            },
            image::imageops::FilterType::Triangle,
        );
        let (w, h) = img.dimensions();
        let (iw, ih) = infer_size(w, h, 512);
        let m = models.entry((iw, ih)).or_insert_with(|| {
            let t = Instant::now();
            let m = Matte::load(&model, iw, ih).expect("load model");
            eprintln!("load+optimise {iw}x{ih}: {:.2}s", t.elapsed().as_secs_f32());
            m
        });
        let _ = m.alpha_small(img.as_raw(), w, h).unwrap(); // warm-up
        let t = Instant::now();
        let runs = 3;
        let mut small = Vec::new();
        for _ in 0..runs {
            small = m.alpha_small(img.as_raw(), w, h).unwrap();
        }
        let ms = t.elapsed().as_secs_f32() * 1000.0 / runs as f32;
        let alpha = upscale(&small, iw, ih, w, h);
        // Fast tier: short side 320 (what the renderer uses by default), same frame.
        let (fw, fh) = infer_size(w, h, 320);
        let fast = models
            .entry((fw, fh))
            .or_insert_with(|| Matte::load(&model, fw, fh).expect("load model"));
        let _ = fast.alpha_small(img.as_raw(), w, h).unwrap();
        let t = Instant::now();
        let fsmall = fast.alpha_small(img.as_raw(), w, h).unwrap();
        let fast_ms = t.elapsed().as_secs_f32() * 1000.0;
        let falpha = upscale(&fsmall, fw, fh, w, h);
        let agree = alpha
            .iter()
            .zip(&falpha)
            .filter(|(a, b)| (**a >= 128) == (**b >= 128))
            .count() as f32
            / alpha.len() as f32;
        let m = models.get(&(iw, ih)).unwrap();
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        // Hand-marked face/chest box per photo (fractions of the frame); centred box for the rest. Top corners are
        // background in every photo.
        let (bx0, by0, bx1, by1) = match name.as_str() {
            "headphones" => (0.25, 0.35, 0.40, 0.60),
            "glasses" => (0.32, 0.40, 0.50, 0.70),
            _ => (0.40, 0.35, 0.60, 0.65),
        };
        let centre = region_mean(&alpha, w, h, bx0, by0, bx1, by1);
        let tl = region_mean(&alpha, w, h, 0.0, 0.0, 0.12, 0.12);
        let tr = region_mean(&alpha, w, h, 0.88, 0.0, 1.0, 0.12);
        let corners = (tl + tr) / 2.0;

        // Flicker: same frame with 1 px shifts + tiny brightness noise, as a static talking head would produce.
        let mut raw_diffs = Vec::new();
        let mut smooth_diffs = Vec::new();
        let mut sm = Smoother::default();
        let mut prev_raw: Option<Vec<f32>> = None;
        let mut prev_sm: Option<Vec<f32>> = None;
        for k in 0..6u32 {
            let mut fr = img.clone();
            let dx = k % 3;
            let shifted = image::imageops::crop_imm(&img, dx, 0, w - 2, h).to_image();
            image::imageops::replace(&mut fr, &shifted, 0, 0);
            for (i, p) in fr.as_mut().iter_mut().enumerate() {
                *p = p.saturating_add(((i as u32 * 2654435761u32.wrapping_add(k)) >> 30) as u8);
            }
            let a = m.alpha_small(fr.as_raw(), w, h).unwrap();
            let s = sm.push(a.clone());
            if let Some(p) = &prev_raw {
                raw_diffs.push(mean_abs_diff(p, &a));
            }
            if let Some(p) = &prev_sm {
                smooth_diffs.push(mean_abs_diff(p, &s));
            }
            prev_raw = Some(a);
            prev_sm = Some(s);
        }
        let fr_raw = raw_diffs.iter().sum::<f32>() / raw_diffs.len() as f32;
        let fr_sm = smooth_diffs.iter().sum::<f32>() / smooth_diffs.len() as f32;
        let ok = centre > 0.8 && corners < 0.2 && fr_sm <= fr_raw + 1e-6 && agree > 0.95;
        eprintln!(
            "{name:<12} {w}x{h} infer {iw}x{ih}: {ms:7.1} ms  fast320 {fast_ms:6.1} ms agree {agree:.3}  centre {centre:.3}  corners {corners:.3}  flicker raw {fr_raw:.4} smoothed {fr_sm:.4}  {}",
            if ok { "PASS" } else { "FAIL" }
        );
        if ok {
            pass += 1;
        }
        if let Some(o) = &out {
            image::GrayImage::from_raw(w, h, alpha.clone())
                .unwrap()
                .save(o.join(format!("{name}-alpha.png")))
                .unwrap();
            // Composite proof: a solid caption bar across the chest, hidden where the person is.
            let mut cap = vec![0u8; (w * h * 4) as usize];
            let (y0, y1) = ((h as f32 * 0.42) as u32, (h as f32 * 0.58) as u32);
            for y in y0..y1 {
                for x in 0..w {
                    let i = ((y * w + x) * 4) as usize;
                    cap[i..i + 4].copy_from_slice(&[240, 180, 60, 255]);
                }
            }
            mask_overlay_premul(&mut cap, &alpha);
            let mut comp = image::RgbImage::new(w, h);
            for (i, px) in comp.pixels_mut().enumerate() {
                let s = &img.as_raw()[i * 3..i * 3 + 3];
                let c = &cap[i * 4..i * 4 + 4];
                let inv = 255 - c[3] as u32;
                *px = image::Rgb(
                    [0, 1, 2].map(|j| ((c[j] as u32 * 255 + s[j] as u32 * inv) / 255) as u8),
                );
            }
            comp.save(o.join(format!("{name}-behind.png"))).unwrap();
        }
    }
    eprintln!("{pass}/{} photos pass", files.len());
    assert!(
        pass * 10 >= files.len() * 8,
        "fewer than 80% of photos pass ({pass}/{})",
        files.len()
    );
}
