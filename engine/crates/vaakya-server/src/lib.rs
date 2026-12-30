//! Vaakya engine HTTP server (axum): crash-safe job queue for transcription,
//! romanization, segmentation, Auto Trim and export, plus usage metering.
//! Called by the Payload app over HTTP with a shared bearer token.

pub mod byok;
pub mod jobs;
pub mod pipeline;
pub mod remote;
pub mod render_api;
pub mod routes;
pub mod sign;

pub use jobs::{Job, JobRequest, JobStatus};
pub use routes::{router, AppState, Config};
