//! NeMo `AudioToMelSpectrogramPreprocessor` as used by AI4Bharat IndicConformer,
//! re-implemented in pure Rust from the model's TorchScript graph
//! (`assets/preprocessor.ts`): pre-emphasis 0.97, reflect pad 256, STFT
//! n_fft 512 / hop 160 / win 400 (symmetric Hann, centred in 512), power 2,
//! 80 Slaney mel bands 0–8 kHz, `ln(x + 2^-24)`, per-feature mean/std
//! normalisation (unbiased std, +1e-5). No dither. Verified against the
//! independent `nemo128.onnx` export (max |Δ| 2.3e-5, see ASR_INDIC_NOTES.md).

pub const SAMPLE_RATE: usize = 16_000;
pub const N_FFT: usize = 512;
pub const HOP: usize = 160;
pub const WIN: usize = 400;
pub const N_MELS: usize = 80;
const N_BINS: usize = N_FFT / 2 + 1;
const LOG_GUARD: f32 = 5.960_464_5e-8; // 2^-24
const STD_EPS: f32 = 1e-5;

/// Log-mel features, row-major `[N_MELS][frames]` (the `[1, 80, T]` encoder input).
#[derive(Debug, Clone)]
pub struct Features {
    pub data: Vec<f32>,
    pub frames: usize,
}

/// Precomputed window + mel filterbank.
pub struct MelFrontend {
    window: [f32; N_FFT],
    /// `[N_BINS][N_MELS]` like the TorchScript constant.
    fb: Vec<f32>,
    twiddle: Vec<(f32, f32)>,
}

impl Default for MelFrontend {
    fn default() -> Self {
        Self::new()
    }
}

fn hz_to_mel(f: f64) -> f64 {
    // Slaney (librosa htk=False)
    let f_sp = 200.0 / 3.0;
    let min_log_hz = 1000.0;
    let min_log_mel = min_log_hz / f_sp;
    let logstep = (6.4f64).ln() / 27.0;
    if f >= min_log_hz {
        min_log_mel + (f / min_log_hz).ln() / logstep
    } else {
        f / f_sp
    }
}

fn mel_to_hz(m: f64) -> f64 {
    let f_sp = 200.0 / 3.0;
    let min_log_hz = 1000.0;
    let min_log_mel = min_log_hz / f_sp;
    let logstep = (6.4f64).ln() / 27.0;
    if m >= min_log_mel {
        min_log_hz * (logstep * (m - min_log_mel)).exp()
    } else {
        f_sp * m
    }
}

/// librosa.filters.mel(sr=16000, n_fft=512, n_mels=80, fmin=0, fmax=8000, norm="slaney").
pub fn slaney_mel_filterbank() -> Vec<f32> {
    let fmax = SAMPLE_RATE as f64 / 2.0;
    let (mmin, mmax) = (hz_to_mel(0.0), hz_to_mel(fmax));
    let pts: Vec<f64> = (0..N_MELS + 2)
        .map(|i| mel_to_hz(mmin + (mmax - mmin) * i as f64 / (N_MELS + 1) as f64))
        .collect();
    let fftf: Vec<f64> = (0..N_BINS)
        .map(|k| fmax * k as f64 / (N_BINS - 1) as f64)
        .collect();
    let mut fb = vec![0f32; N_BINS * N_MELS];
    for m in 0..N_MELS {
        let (lo, c, hi) = (pts[m], pts[m + 1], pts[m + 2]);
        let enorm = 2.0 / (hi - lo);
        for (k, &f) in fftf.iter().enumerate() {
            let lower = (f - lo) / (c - lo);
            let upper = (hi - f) / (hi - c);
            let w = lower.min(upper).max(0.0);
            fb[k * N_MELS + m] = (w * enorm) as f32;
        }
    }
    fb
}

impl MelFrontend {
    pub fn new() -> Self {
        let mut window = [0f32; N_FFT];
        let off = (N_FFT - WIN) / 2;
        for i in 0..WIN {
            // torch.hann_window(400, periodic=False)
            let v = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (WIN - 1) as f64).cos();
            window[off + i] = v as f32;
        }
        let twiddle = (0..N_FFT / 2)
            .map(|k| {
                let a = -2.0 * std::f64::consts::PI * k as f64 / N_FFT as f64;
                (a.cos() as f32, a.sin() as f32)
            })
            .collect();
        Self {
            window,
            fb: slaney_mel_filterbank(),
            twiddle,
        }
    }

    /// In-place iterative radix-2 FFT of length N_FFT.
    fn fft(&self, re: &mut [f32; N_FFT], im: &mut [f32; N_FFT]) {
        let n = N_FFT;
        let mut j = 0;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let step = n / len;
            for s in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let (wr, wi) = self.twiddle[k * step];
                    let (a, b) = (s + k, s + k + len / 2);
                    let tr = re[b] * wr - im[b] * wi;
                    let ti = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }

    /// 16 kHz mono PCM → normalised log-mel features.
    pub fn compute(&self, pcm: &[f32]) -> Features {
        let n = pcm.len();
        // pre-emphasis: y[0]=x[0], y[t]=x[t]-0.97 x[t-1]
        let mut y = Vec::with_capacity(n + N_FFT);
        let pad = N_FFT / 2;
        let pre: Vec<f32> = (0..n)
            .map(|t| {
                if t == 0 {
                    pcm[0]
                } else {
                    pcm[t] - 0.97 * pcm[t - 1]
                }
            })
            .collect();
        // reflect pad (torch "reflect": excludes the edge sample); zero pad if too short.
        let refl = |i: isize| -> f32 {
            if n == 0 {
                return 0.0;
            }
            let last = n as isize - 1;
            let mut k = i;
            if k < 0 {
                k = -k;
            }
            if k > last {
                k = 2 * last - k;
            }
            if k < 0 || k > last {
                0.0
            } else {
                pre[k as usize]
            }
        };
        for i in 0..(n + 2 * pad) {
            y.push(refl(i as isize - pad as isize));
        }
        let frames = n / HOP + 1;
        let mut mel = vec![0f32; N_MELS * frames];
        let mut re = [0f32; N_FFT];
        let mut im = [0f32; N_FFT];
        let mut pw = [0f32; N_BINS];
        for t in 0..frames {
            let s = t * HOP;
            for i in 0..N_FFT {
                re[i] = y.get(s + i).copied().unwrap_or(0.0) * self.window[i];
                im[i] = 0.0;
            }
            self.fft(&mut re, &mut im);
            for k in 0..N_BINS {
                pw[k] = re[k] * re[k] + im[k] * im[k];
            }
            for m in 0..N_MELS {
                let mut acc = 0f32;
                for (k, p) in pw.iter().enumerate() {
                    acc += p * self.fb[k * N_MELS + m];
                }
                mel[m * frames + t] = (acc + LOG_GUARD).ln();
            }
        }
        // per-feature normalisation over the valid length (== frames here)
        let l = frames;
        for m in 0..N_MELS {
            let row = &mut mel[m * frames..(m + 1) * frames];
            let mean = row.iter().sum::<f32>() / l as f32;
            let var = if l > 1 {
                row.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / (l - 1) as f32
            } else {
                0.0
            };
            let std = var.max(LOG_GUARD).sqrt();
            for v in row.iter_mut() {
                *v = (*v - mean) / (std + STD_EPS);
            }
        }
        Features { data: mel, frames }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_count_matches_nemo() {
        let fe = MelFrontend::new();
        let f = fe.compute(&vec![0.01; 16_000]);
        assert_eq!(f.frames, 101);
        assert_eq!(f.data.len(), 80 * 101);
        assert!(f.data.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn filterbank_rows_are_triangles() {
        let fb = slaney_mel_filterbank();
        // every mel band has some weight, none negative
        for m in 0..N_MELS {
            let s: f32 = (0..N_BINS).map(|k| fb[k * N_MELS + m]).sum();
            assert!(s > 0.0, "band {m}");
        }
        assert!(fb.iter().all(|v| *v >= 0.0));
    }

    #[test]
    fn fft_of_sine_peaks_at_its_bin() {
        let fe = MelFrontend::new();
        let mut re = [0f32; N_FFT];
        let mut im = [0f32; N_FFT];
        for (i, r) in re.iter_mut().enumerate() {
            *r = (2.0 * std::f32::consts::PI * 32.0 * i as f32 / N_FFT as f32).sin();
        }
        fe.fft(&mut re, &mut im);
        let mag: Vec<f32> = (0..N_BINS).map(|k| re[k].hypot(im[k])).collect();
        let peak = mag
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        assert_eq!(peak, 32);
    }

    #[test]
    fn tiny_input_does_not_panic() {
        let fe = MelFrontend::new();
        assert_eq!(fe.compute(&[]).frames, 1);
        assert_eq!(fe.compute(&[0.1; 100]).frames, 1);
    }

    /// Parity with the filterbank stored in the model's TorchScript graph
    /// (extracted to models/indicconformer-600m/melfb_257x80.f32). Skipped when absent.
    #[test]
    fn filterbank_matches_model_constant_when_present() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/indicconformer-600m/melfb_257x80.f32");
        let Ok(bytes) = std::fs::read(&p) else {
            eprintln!("skip: {} absent", p.display());
            return;
        };
        let theirs: Vec<f32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        let ours = slaney_mel_filterbank();
        let d = ours
            .iter()
            .zip(&theirs)
            .map(|(a, b)| (a - b).abs())
            .fold(0f32, f32::max);
        assert!(d < 1e-6, "max diff {d}");
    }
}
