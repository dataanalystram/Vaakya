//! vaakya-mcp: a Model Context Protocol server (protocol 2025-06-18) for Vaakya.
//!
//! Transports: stdio (one JSON-RPC message per line) and Streamable HTTP (axum, `POST/DELETE /mcp`).
//! Every tool calls the Vaakya app API (Payload) with the user's personal API key; Payload checks the
//! plan and proxies engine work. See docs/MCP.md.

pub mod api;
pub mod fetch;
pub mod http;
pub mod protocol;
pub mod stdio;
pub mod timeline;
pub mod tools;

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Config {
    /// Allow importing from private/loopback addresses (local development and tests only).
    pub allow_private_urls: bool,
    pub max_download_bytes: u64,
    pub download_timeout: Duration,
    /// How often `transcribe` polls while waiting.
    pub poll_interval: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            allow_private_urls: false,
            max_download_bytes: 2 << 30,
            download_timeout: Duration::from_secs(1800),
            poll_interval: Duration::from_secs(3),
        }
    }
}

impl Config {
    /// Reads `VAAKYA_MCP_ALLOW_PRIVATE_URLS`, `VAAKYA_MCP_MAX_DOWNLOAD_MB`.
    pub fn from_env() -> Self {
        let mut c = Self::default();
        if let Ok(v) = std::env::var("VAAKYA_MCP_ALLOW_PRIVATE_URLS") {
            c.allow_private_urls = v == "1" || v.eq_ignore_ascii_case("true");
        }
        if let Some(mb) = std::env::var("VAAKYA_MCP_MAX_DOWNLOAD_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
        {
            c.max_download_bytes = mb.max(1) << 20;
        }
        c
    }
}
