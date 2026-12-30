//! Vaakya core engine: everything that processes media or text, in Rust.
//!
//! Modules are pure (no network, no keys). ASR lives in `vaakya-asr` so this
//! crate compiles fast and can be tested without model files.

pub mod audio;
pub mod config;
pub mod export;
pub mod metering;
pub mod retime;
pub mod segment;
pub mod translit;
pub mod trim;
pub mod types;
pub mod vad;

pub use types::{Transcript, Word};
