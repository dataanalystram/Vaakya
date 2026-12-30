//! stdio transport: newline-delimited JSON-RPC on stdin/stdout; logs go to stderr only.

use crate::protocol::{error_response, Server, Session, INVALID_REQUEST, PARSE_ERROR};
use serde_json::Value;
use std::io::{BufRead, Write};

/// Handles one input line; returns the line to write back, if any.
pub fn handle_line(server: &Server, session: &Session, line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let reply = match serde_json::from_str::<Value>(line) {
        Err(e) => Some(error_response(
            Value::Null,
            PARSE_ERROR,
            &format!("Parse error: {e}"),
        )),
        Ok(Value::Array(_)) => Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "JSON-RPC batches are not supported (MCP 2025-06-18)",
        )),
        Ok(v) => server.handle(session, &v),
    };
    reply.map(|r| serde_json::to_string(&r).expect("json"))
}

/// Runs until stdin closes. Requests run on their own threads (a long `transcribe` wait does not
/// block `ping` or other calls); `initialize` and notifications are handled in order.
pub fn run<R: BufRead, W: Write + Send>(
    server: &Server,
    session: &Session,
    input: R,
    output: W,
) -> std::io::Result<()> {
    let out = std::sync::Mutex::new(output);
    let write = |line: String| {
        if let Ok(mut o) = out.lock() {
            let _ = o
                .write_all(line.as_bytes())
                .and_then(|_| o.write_all(b"\n"))
                .and_then(|_| o.flush());
        }
    };
    std::thread::scope(|scope| -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            let inline = serde_json::from_str::<Value>(&line)
                .map(|v| {
                    v.get("id").is_none()
                        || v.get("method").and_then(Value::as_str) == Some("initialize")
                })
                .unwrap_or(true);
            if inline {
                if let Some(r) = handle_line(server, session, &line) {
                    write(r);
                }
            } else {
                let write = &write;
                scope.spawn(move || {
                    if let Some(r) = handle_line(server, session, &line) {
                        write(r);
                    }
                });
            }
        }
        Ok(())
    })
}
