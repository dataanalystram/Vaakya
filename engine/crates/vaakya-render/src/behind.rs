//! Captions behind the speaker: a second ffmpeg decodes the source at the output frame size and rate, the person
//! matte (`vaakya-matte`, MODNet) runs on captioned frames, and caption pixels are hidden where the person is in
//! front. The video itself still goes through the normal ffmpeg overlay, so with the option off nothing changes.

#[cfg(not(feature = "matte"))]
use std::path::Path;

#[cfg(not(feature = "matte"))]
use crate::video::{RenderError, RenderRequest};

/// Hide caption pixels behind the person on a straight-alpha RGBA overlay: `a' = a * (255 - p) / 255`.
pub fn mask_straight(rgba: &mut [u8], person: &[u8]) {
    for (px, &p) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(person) {
        if p != 0 && px[3] != 0 {
            px[3] = ((px[3] as u32 * (255 - p as u32) + 127) / 255) as u8;
        }
    }
}

#[cfg(not(feature = "matte"))]
pub struct Behind {
    pub matted: u64,
}

#[cfg(not(feature = "matte"))]
impl Behind {
    pub fn start(
        _: &RenderRequest,
        _: &Path,
        _: u32,
        _: u32,
        _: u32,
        _: f64,
    ) -> Result<Self, RenderError> {
        Err(RenderError::Bad(
            "captions behind the speaker need the engine built with the `matte` feature".into(),
        ))
    }
    pub fn next_frame(&mut self, _: bool) -> Result<Option<&[u8]>, RenderError> {
        Ok(None)
    }
}

#[cfg(feature = "matte")]
pub use imp::Behind;

#[cfg(feature = "matte")]
mod imp {
    use std::io::Read;
    use std::path::{Path, PathBuf};
    use std::process::{Child, ChildStdout, Command, Stdio};

    use vaakya_matte::{infer_size, upscale, Matte, Smoother};

    use crate::video::{RenderError, RenderRequest};

    /// Short side of the matte's inference size. 320 agrees with 512 on >99 % of pixels (reports/behind_speaker).
    pub const MATTE_SHORT: u32 = 320;

    pub struct Behind {
        child: Child,
        out: ChildStdout,
        matte: Matte,
        smooth: Smoother,
        rgb: Vec<u8>,
        small: Option<Vec<f32>>,
        alpha: Vec<u8>,
        w: u32,
        h: u32,
        every: u64,
        frame: u64,
        since: u64,
        eof: bool,
        pub matted: u64,
    }

    impl Behind {
        pub fn start(
            req: &RenderRequest,
            src: &Path,
            w: u32,
            h: u32,
            fps: u32,
            duration: f64,
        ) -> Result<Self, RenderError> {
            let model: PathBuf = req
                .matte_model
                .clone()
                .or_else(|| std::env::var_os("VAAKYA_MATTE_MODEL").map(PathBuf::from))
                .filter(|p| p.exists())
                .ok_or_else(|| RenderError::Bad("captions behind the speaker: matte model not found (set VAAKYA_MATTE_MODEL)".into()))?;
            let (iw, ih) = infer_size(w, h, MATTE_SHORT);
            let matte = Matte::load(&model, iw, ih).map_err(|e| RenderError::Bad(e.to_string()))?;
            let fit = crate::video::fit_filter_pub(req.fit, w, h, req.background);
            let mut child = Command::new("ffmpeg")
                .args(["-nostdin", "-v", "error", "-i"])
                .arg(src)
                .args([
                    "-vf",
                    &format!("{fit},setsar=1,fps={fps}"),
                    "-t",
                    &format!("{duration:.3}"),
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgb24",
                    "pipe:1",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()?;
            let out = child
                .stdout
                .take()
                .ok_or_else(|| RenderError::Ffmpeg("matte decoder: no stdout".into()))?;
            Ok(Self {
                child,
                out,
                matte,
                smooth: Smoother::default(),
                rgb: vec![0; (w * h * 3) as usize],
                small: None,
                alpha: vec![0; (w * h) as usize],
                w,
                h,
                every: req.matte_every.max(1) as u64,
                frame: 0,
                since: u64::MAX,
                eof: false,
                matted: 0,
            })
        }

        /// Advance one output frame. Returns the person alpha (frame size) when this frame carries a caption.
        pub fn next_frame(&mut self, captioned: bool) -> Result<Option<&[u8]>, RenderError> {
            self.frame += 1;
            if !self.eof && self.out.read_exact(&mut self.rgb).is_err() {
                self.eof = true; // source shorter than the timeline: keep the last matte
            }
            if !captioned {
                return Ok(None);
            }
            if self.small.is_none() || self.since >= self.every - 1 {
                if !self.eof || self.small.is_none() {
                    let s = self
                        .matte
                        .alpha_small(&self.rgb, self.w, self.h)
                        .map_err(|e| RenderError::Bad(e.to_string()))?;
                    let s = self.smooth.push(s);
                    let (iw, ih) = self.matte.infer_dims();
                    self.alpha = upscale(&s, iw, ih, self.w, self.h);
                    self.small = Some(s);
                    self.matted += 1;
                }
                self.since = 0;
            } else {
                self.since += 1;
            }
            Ok(Some(&self.alpha))
        }
    }

    impl Drop for Behind {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_hides_only_where_person() {
        let mut px = vec![255, 255, 255, 200, 255, 255, 255, 200, 9, 9, 9, 0];
        mask_straight(&mut px, &[0, 255, 255]);
        assert_eq!(px[3], 200);
        assert_eq!(px[7], 0);
        assert_eq!(px[11], 0);
        let mut half = vec![1, 2, 3, 200];
        mask_straight(&mut half, &[128]);
        assert_eq!(half[3], 100);
        assert_eq!(&half[..3], &[1, 2, 3]);
    }
}
