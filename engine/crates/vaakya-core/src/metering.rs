//! Usage metering. The engine measures what it processed and records it in
//! an append-only, idempotent JSONL ledger (crash-safe: one fsync'd line per
//! record). Plans/credits/prices live in the Payload app, which reads these
//! records; the engine only measures and enforces a quota it is given.

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Meter {
    /// Seconds of audio submitted for transcription (captions).
    CaptionSeconds,
    /// Seconds of footage analysed by Auto Trim.
    TrimSeconds,
    /// Seconds of audio whose transcript was transliterated/translated.
    TranslitSeconds,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageRecord {
    pub job_id: String,
    pub account: String,
    pub meter: Meter,
    /// Exact measured seconds.
    pub seconds: f64,
    /// Seconds billed (rounded up to whole seconds, minimum 1).
    pub billed_seconds: u64,
    pub at_unix: u64,
    #[serde(default)]
    pub detail: serde_json::Value,
}

/// Billing rounds measured seconds up to the next whole second (min 1).
pub fn billed_seconds(seconds: f64) -> u64 {
    if seconds <= 0.0 {
        0
    } else {
        (seconds.ceil() as u64).max(1)
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum QuotaError {
    #[error("insufficient {meter:?} balance: need {need}s, have {have}s")]
    Insufficient { meter: Meter, need: u64, have: u64 },
}

/// Remaining balances handed to the engine by the account system.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Quota {
    pub caption_seconds: Option<u64>,
    pub trim_seconds: Option<u64>,
    pub translit_seconds: Option<u64>,
}

impl Quota {
    /// `None` balance = unmetered (internal/dev use).
    pub fn check(&self, meter: Meter, seconds: f64) -> Result<(), QuotaError> {
        let have = match meter {
            Meter::CaptionSeconds => self.caption_seconds,
            Meter::TrimSeconds => self.trim_seconds,
            Meter::TranslitSeconds => self.translit_seconds,
        };
        let need = billed_seconds(seconds);
        match have {
            Some(h) if h < need => Err(QuotaError::Insufficient {
                meter,
                need,
                have: h,
            }),
            _ => Ok(()),
        }
    }
}

/// Append-only JSONL ledger; `(job_id, meter)` is the idempotency key.
pub struct Ledger {
    path: PathBuf,
}

impl Ledger {
    pub fn open(path: &Path) -> std::io::Result<Self> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        if !path.exists() {
            File::create(path)?;
        }
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    pub fn records(&self) -> std::io::Result<Vec<UsageRecord>> {
        let f = File::open(&self.path)?;
        Ok(BufReader::new(f)
            .lines()
            .map_while(Result::ok)
            .filter_map(|l| serde_json::from_str(&l).ok()) // a torn last line is skipped
            .collect())
    }

    /// Append unless a record with the same key exists. Returns true if written.
    pub fn record(&self, r: &UsageRecord) -> std::io::Result<bool> {
        if self
            .records()?
            .iter()
            .any(|x| x.job_id == r.job_id && x.meter == r.meter)
        {
            return Ok(false);
        }
        let existing = std::fs::read(&self.path)?;
        let mut f = OpenOptions::new().append(true).open(&self.path)?;
        let mut line = String::new();
        if existing.last().is_some_and(|b| *b != b'\n') {
            line.push('\n'); // terminate a torn line left by a crash
        }
        line.push_str(&serde_json::to_string(r).map_err(std::io::Error::other)?);
        line.push('\n');
        f.write_all(line.as_bytes())?;
        f.sync_all()?;
        Ok(true)
    }

    pub fn total_billed(&self, account: &str, meter: Meter) -> std::io::Result<u64> {
        Ok(self
            .records()?
            .iter()
            .filter(|r| r.account == account && r.meter == meter)
            .map(|r| r.billed_seconds)
            .sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(job: &str, s: f64) -> UsageRecord {
        UsageRecord {
            job_id: job.into(),
            account: "u1".into(),
            meter: Meter::CaptionSeconds,
            seconds: s,
            billed_seconds: billed_seconds(s),
            at_unix: 0,
            detail: serde_json::Value::Null,
        }
    }

    #[test]
    fn rounding() {
        assert_eq!(billed_seconds(0.0), 0);
        assert_eq!(billed_seconds(0.2), 1);
        assert_eq!(billed_seconds(59.01), 60);
        assert_eq!(billed_seconds(60.0), 60);
    }

    #[test]
    fn quota() {
        let q = Quota {
            caption_seconds: Some(120),
            ..Default::default()
        };
        assert!(q.check(Meter::CaptionSeconds, 119.5).is_ok());
        assert!(q.check(Meter::CaptionSeconds, 120.5).is_err());
        assert!(q.check(Meter::TrimSeconds, 1e6).is_ok());
    }

    #[test]
    fn ledger_idempotent_and_survives_torn_line() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("usage.jsonl");
        let l = Ledger::open(&p).unwrap();
        assert!(l.record(&rec("j1", 10.2)).unwrap());
        assert!(!l.record(&rec("j1", 10.2)).unwrap());
        assert!(l.record(&rec("j2", 5.0)).unwrap());
        // simulate a crash mid-write
        let mut f = OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(b"{\"job_id\":\"j3\",\"acc").unwrap();
        let l2 = Ledger::open(&p).unwrap();
        assert_eq!(l2.records().unwrap().len(), 2);
        assert_eq!(l2.total_billed("u1", Meter::CaptionSeconds).unwrap(), 16);
        assert!(l2.record(&rec("j4", 1.0)).unwrap());
        assert_eq!(l2.records().unwrap().len(), 3);
    }
}
