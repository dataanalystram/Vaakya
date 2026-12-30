//! `vaakya-mcp` binary.
//!
//!   vaakya-mcp [stdio]                 stdio transport (Claude Desktop / Claude Code local)
//!   vaakya-mcp http [--bind ADDR]      Streamable HTTP transport on http://ADDR/mcp
//!
//! Environment:
//!   VAAKYA_API_URL                 Vaakya app URL, e.g. https://app.example.com (required)
//!   VAAKYA_API_KEY                 personal API key (stdio only; HTTP clients send their own)
//!   VAAKYA_MCP_BIND                HTTP bind address (default 127.0.0.1:8787)
//!   VAAKYA_MCP_ALLOWED_ORIGINS     comma-separated browser Origins allowed on HTTP
//!   VAAKYA_MCP_MAX_DOWNLOAD_MB     import size cap for create_project_from_url (default 2048)
//!   VAAKYA_MCP_ALLOW_PRIVATE_URLS  1 = allow importing from private/local addresses (dev only)

use std::sync::Arc;
use vaakya_mcp::api::{key_looks_valid, VaakyaClient};
use vaakya_mcp::http::{router, HttpConfig};
use vaakya_mcp::protocol::{Server, Session};
use vaakya_mcp::Config;

const HELP: &str = "vaakya-mcp — Model Context Protocol server for Vaakya

USAGE:
  vaakya-mcp [stdio]                 run over stdin/stdout (default)
  vaakya-mcp http [--bind ADDR]      run Streamable HTTP on http://ADDR/mcp (default 127.0.0.1:8787)

ENV:
  VAAKYA_API_URL       Vaakya app URL, e.g. https://app.example.com (required)
  VAAKYA_API_KEY       your personal API key from Vaakya → Settings → API keys (stdio)
  VAAKYA_MCP_ALLOWED_ORIGINS, VAAKYA_MCP_MAX_DOWNLOAD_MB, VAAKYA_MCP_ALLOW_PRIVATE_URLS
See docs/MCP.md.";

fn fail(msg: &str) -> ! {
    eprintln!("vaakya-mcp: {msg}");
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HELP}");
        return;
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("vaakya-mcp {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let api_url = std::env::var("VAAKYA_API_URL").unwrap_or_default();
    if !(api_url.starts_with("https://") || api_url.starts_with("http://")) {
        fail("set VAAKYA_API_URL to your Vaakya app URL (e.g. https://app.example.com)");
    }
    let server = Arc::new(Server::new(Config::from_env()));
    match args.first().map(String::as_str).unwrap_or("stdio") {
        "stdio" => {
            let key = std::env::var("VAAKYA_API_KEY").unwrap_or_default();
            if !key_looks_valid(key.trim()) {
                fail("set VAAKYA_API_KEY to your personal API key (Vaakya → Settings → API keys; it starts with vk_)");
            }
            let session = Session::new(VaakyaClient::new(&api_url, key.trim()));
            eprintln!(
                "vaakya-mcp {} on stdio → {}",
                env!("CARGO_PKG_VERSION"),
                session.client.api_root()
            );
            let stdin = std::io::stdin();
            if let Err(e) =
                vaakya_mcp::stdio::run(&server, &session, stdin.lock(), std::io::stdout())
            {
                fail(&format!("stdio error: {e}"));
            }
        }
        "http" => {
            let mut bind =
                std::env::var("VAAKYA_MCP_BIND").unwrap_or_else(|_| "127.0.0.1:8787".into());
            if let Some(i) = args.iter().position(|a| a == "--bind") {
                bind = args
                    .get(i + 1)
                    .cloned()
                    .unwrap_or_else(|| fail("--bind needs an address"));
            }
            let mut cfg = HttpConfig::new(&api_url);
            cfg.allowed_origins = std::env::var("VAAKYA_MCP_ALLOWED_ORIGINS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .unwrap_or_else(|e| fail(&e.to_string()));
            rt.block_on(async move {
                let listener = tokio::net::TcpListener::bind(&bind)
                    .await
                    .unwrap_or_else(|e| fail(&format!("cannot bind {bind}: {e}")));
                eprintln!(
                    "vaakya-mcp {} Streamable HTTP on http://{bind}/mcp → {}",
                    env!("CARGO_PKG_VERSION"),
                    vaakya_mcp::api::normalise_api_root(&api_url)
                );
                axum::serve(listener, router(server, cfg))
                    .with_graceful_shutdown(async {
                        let _ = tokio::signal::ctrl_c().await;
                    })
                    .await
                    .unwrap_or_else(|e| fail(&e.to_string()));
            });
        }
        other => fail(&format!(
            "unknown command '{other}' (use stdio or http; --help)"
        )),
    }
}
