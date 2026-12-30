//! Audio I/O. Decoding of arbitrary containers goes through the `ffmpeg` CLI
//! (LGPL/GPL binary, invoked as a separate process, not linked).

use crate::config::SAMPLE_RATE;
use std::path::Path;
use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("ffmpeg failed: {0}")]
    Ffmpeg(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("wav: {0}")]
    Wav(#[from] hound::Error),
}

/// Decode any media file ffmpeg understands to 16 kHz mono f32 samples.
pub fn decode_to_pcm(path: &Path) -> Result<Vec<f32>, AudioError> {
    let out = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar"])
        .arg(SAMPLE_RATE.to_string())
        .args(["-f", "f32le", "-"])
        .output()?;
    if !out.status.success() {
        return Err(AudioError::Ffmpeg(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(out
        .stdout
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect())
}

/// Read a WAV file (any int/float format) as mono f32. Does not resample.
pub fn read_wav(path: &Path) -> Result<(Vec<f32>, u32), AudioError> {
    let mut r = hound::WavReader::open(path)?;
    let spec = r.spec();
    let ch = spec.channels.max(1) as usize;
    let raw: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = (1i64 << (spec.bits_per_sample - 1)) as f32;
            r.samples::<i32>()
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<_, _>>()?
        }
    };
    let mono = raw
        .chunks(ch)
        .map(|c| c.iter().sum::<f32>() / c.len() as f32)
        .collect();
    Ok((mono, spec.sample_rate))
}

/// Write mono f32 samples as 16-bit PCM WAV.
pub fn write_wav(path: &Path, samples: &[f32], rate: u32) -> Result<(), AudioError> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec)?;
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        w.write_sample(v)?;
    }
    w.finalize()?;
    Ok(())
}

/// Duration in seconds of a 16 kHz sample buffer.
pub fn duration_secs(samples: &[f32]) -> f64 {
    samples.len() as f64 / SAMPLE_RATE as f64
}

/// Media duration via ffprobe (container duration).
pub fn probe_duration(path: &Path) -> Result<f64, AudioError> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()?;
    if !out.status.success() {
        return Err(AudioError::Ffmpeg(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .map_err(|e| AudioError::Ffmpeg(format!("bad duration: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.wav");
        let s: Vec<f32> = (0..16000)
            .map(|i| ((i as f32) * 0.05).sin() * 0.5)
            .collect();
        write_wav(&p, &s, SAMPLE_RATE).unwrap();
        let (r, rate) = read_wav(&p).unwrap();
        assert_eq!(rate, SAMPLE_RATE);
        assert_eq!(r.len(), s.len());
        assert!((r[100] - s[100]).abs() < 1e-3);
        assert!((duration_secs(&r) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn ffmpeg_decode_matches_wav() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.wav");
        let s: Vec<f32> = (0..8000).map(|i| ((i as f32) * 0.03).sin() * 0.4).collect();
        write_wav(&p, &s, SAMPLE_RATE).unwrap();
        let d = decode_to_pcm(&p).unwrap();
        assert_eq!(d.len(), s.len());
        let dur = probe_duration(&p).unwrap();
        assert!((dur - 0.5).abs() < 0.01);
    }

    #[test]
    fn decode_missing_file_errors() {
        assert!(decode_to_pcm(Path::new("/nonexistent/x.mp4")).is_err());
    }
}
