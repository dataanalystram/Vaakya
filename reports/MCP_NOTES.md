# vaakya-mcp — crash-safe progress log
(append-only; newest at bottom. Resume from last "NEXT:" line.)

## 2026-12-24 19:15 GMT — start
Scope: only crates/vaakya-mcp, workspace members line, docs/MCP.md. vaakya-server/vaakya-providers owned by another agent.
Target: CARGO_TARGET_DIR=/workspace/.cache/vaakya-target, CARGO_BUILD_JOBS=2.
NEXT: env check (cc/clang missing?), read routes.rs + Payload proxy, design crate.

## 19:35 — env + design
Env: apt build-essential/clang/libclang-dev/cmake reinstalled (sandbox reset). cargo at /workspace/.cargo (RUSTUP_HOME=/workspace/.rustup).
API surface (Payload, all under <APP>/api, auth `Authorization: Bearer vk_<12hex>_<secret>`; Free keys read-only → non-GET 403):
 me/summary · projects (REST list/get/patch/create) · uploads (POST, PUT parts/:n or presigned R2, complete, GET) ·
 engine/styles?q · engine/fonts?q&script · engine/projects/:id/{transcribe,sync,trim-toggle,export-captions,render,renders/:rid[/file]} · library/music.
GAPS in Payload (not mine to fix): no translation endpoint (transcribe translate_to → honest tool error, nothing started);
no URL import (MCP downloads URL itself → resumable upload → project); export-captions is POST so read-only (Free) keys
cannot get SRT; Payload sanitizeTimeline ignores trimPlan (auto-trim cuts may not reach timeline renders) — observation only.
Design: blocking ureq client (spawn_blocking in HTTP), timeline edits = GET project → mutate timeline JSON → PATCH.
NEXT: write crate files.

## 20:05 — crate source written (not yet compiled; shared target lock held by other agent's build)
crates/vaakya-mcp/src: lib.rs (Config), api.rs (ureq client, error mapping), fetch.rs (URL download, SSRF guard),
timeline.rs (pure timeline edits + unit tests), tools.rs (20 tools), protocol.rs (lifecycle/tools/resources/prompts),
stdio.rs (threaded per request), http.rs (axum Streamable HTTP, sessions, origin check, key-bound), main.rs.
Helper (my scratch, not in repo): /workspace/projects/1f589162-2f54-42c3-aeb4-d10fbfbfca99/work/mcp_bg.sh <log> <cargo args>.
NEXT: tests/mcp.rs with axum mock Payload API; build; fix; fmt/clippy; docs/MCP.md.

## 20:30 — tests + docs written
tests/mock/mod.rs (axum mock of the Payload routes, same auth rules, records requests) + tests/mcp.rs (16 tests:
handshake, versions, tools/list, every tool, resources/prompts, auth bad/read-only, stdio binary x2, HTTP transport).
docs/MCP.md written (Claude Desktop stdio + mcp-remote, Claude Code stdio/http verified against docs.anthropic.com
claude-code/mcp page, generic clients, key creation, security). Settings → API keys UI page NOT found in
web/src/app/(app)/settings (only ai/) — docs give POST /api/keys fallback.
Dep build (mcp_build0) still compiling deps on JuiceFS.
NEXT: wait for build, then `test -p vaakya-mcp` (log mcp_test1), fix, fmt, clippy -D warnings.

## clippy -D warnings GREEN (logs/mcp_clippy2.log) after one fix (needless_lifetimes). Added auto_trim use of new Payload
POST /engine/projects/:id/trim-plan (plans from transcript, no debit) + replan option. Running tests in same log.
NEXT: read test results, fix.

## test run 1 (logs/mcp_clippy2.log): lib unit 9/9 PASS; integration 4/18 — 14 failed only because ureq honours the
sandbox HTTP(S)_PROXY and sent 127.0.0.1 mock traffic to the proxy (403). Fix: tests set NO_PROXY=127.0.0.1,localhost
once (mock::no_proxy_for_loopback). Production keeps honouring proxy env + NO_PROXY. Re-run: logs/mcp_test2.log
(queued behind other agents' whisper builds on the shared target lock).
NEXT: read mcp_test2, fix, final clippy+fmt.

## TESTS GREEN (logs/mcp_test2.log): lib unit 9/9, integration 18/18 (protocol, every tool vs mock, auth, stdio binary, HTTP).
fmt --check OK (logs/mcp_gate3.log); final clippy -D warnings running in same log.
NOT TESTED: real Claude Desktop/Code client; real Payload app + engine (only the axum mock); direct-to-R2 presigned
part path (mock uses app-server parts); real proxy/TLS; long downloads; transcription against real ASR.

## Payload renamed upload routes to /api/media-uploads/* (account.ts) — client, mock and docs updated; re-running gates (logs/mcp_gate4.log).
