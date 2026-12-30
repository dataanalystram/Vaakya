# Engine notes — crash-safe log (append-only, newest at bottom)

## 2026-12-24 19:20 GMT — session start (providers + routing + fmt/clippy)
Sandbox reset: rust toolchain present at /workspace/.cargo (1.100.1); clang/cmake being installed via apt by another agent.
Target dir CARGO_TARGET_DIR=/workspace/.cache/vaakya-target, CARGO_BUILD_JOBS=2.
Web contract (read only, web/src/lib/transcribe.ts): JobRequest gets `provider: {kind, base_url, api_key, model}` when the
project uses an own key; provider ids from web/src/lib/byok/providers.ts: groq, openai, gemini, deepgram, assemblyai,
elevenlabs, sarvam, anthropic, openrouter, ollama, lmstudio, whispercpp, openai-compatible.
Plan: 1) fmt + render/server tests + clippy 2) crates/vaakya-providers (ureq, blocking; Asr/Llm/Tts traits)
3) RoutingProfile (lang × task → provider + fallbacks) wired into server JobRequest 4) mock-HTTP tests.

## 19:45 — fmt gate + providers crate written
`cargo fmt --all -- --check` → rc 0 at session start (render/server already formatted by someone; nothing to change).
Build of render+server tests running (logs/eng_rs_build1.log). Another agent added crates/vaakya-mcp to members; I appended
crates/vaakya-providers after it (no other Cargo.toml edits).
Written: crates/vaakya-providers/src/{lib,http,audio,words,openai,deepgram,assemblyai,elevenlabs,gemini,sarvam,routing,chain}.rs.
Design: ProviderAsr::transcribe_detailed → ProviderTranscript{transcript, needs_alignment, roman}; ByokAsr wraps it as vaakya_asr::Asr.
Llm trait (complete + run(TextRequest) line-preserving JSON array), Tts trait. ProviderSpec.api_key is skip_serializing (job
JSON on disk never holds a key; Debug masks it). RoutingProfile = user overrides over default_rules(); lang → group (indic/world) → *.
NEXT: mock-HTTP tests, server wiring.

## 19:58 — server wiring written; build 1 OOM
logs/eng_rs_build1.log: rustc (syn) SIGKILL (OOM: / is tmpfs with ~3.3 GB shared + other agents' builds/pnpm). Retrying smaller:
providers first (logs/eng_prov_build1.log), then server/render.
Server: jobs.rs JobRequest += provider (web field), providers, routing; src/byok.rs (plan: chain + Apex roman_direct + BYOK
romanizer; /v1/routing/resolve; /v1/text); pipeline.rs run_with(Ext) (run() unchanged signature), JobResult += asr_provider,
byok, needs_alignment, roman_provider (serde default); routes.rs process() uses the plan, rewrites usage detail.asr/byok.
Billing rule: legacy `provider` without `routing` = that provider only (never falls back to our pool).

## 20:05 — web already sends `routing` (web/src/lib/routing.ts, other agent) + single `provider`
Adjusted plan(): when `provider` is present it always runs first; default-rule built-ins are dropped (no silent pool use);
built-ins stay only if the user's own rule lists them. Apex (builtin) only when no own key. Web only sends the ASR key, so
BYOK transliterate/translate rules resolve to built-ins until web also sends `providers` (all keys) — flagged for web owner.
Build queue: shared target lock held by other agents (whisper-rs-sys cmake build, asr/mcp checks); mine waiting since 19:27.

## 20:30 — providers test run 1: compiles; 14/16 integration fail with "CONNECT proxy failed 403"
Sandbox sets HTTP(S)_PROXY and ureq used it even for 127.0.0.1. Fix (also right for production: Ollama/LM Studio/whisper.cpp
on LAN must not go through a corporate proxy): http.rs keeps a proxy-less agent for loopback/private/.local hosts
(is_local_url, unit-tested). Unit tests 10/10 passed in run 1. Re-running (logs/eng_prov_test2.log).

## 2026-12-27 17:55 GMT — gates session (fmt/clippy/tests all crates)
Reinstalled clang/cmake/build-essential/libclang-dev (sandbox reset).
clippy run1: only error = render presets.rs 'mod more' missing (presets agent mid-edit; file appeared after). ent() removed from render tests/timeline.rs; cargo fmt --all applied (byok.rs assert).
providers tests GREEN with HTTP(S)_PROXY set and no NO_PROXY: unit 11/11, tests/providers.rs 16/16, doc 0 (logs/gate_test_prov1.log) — http.rs loopback bypass verified.
core GREEN unit 40/40; mcp GREEN unit 9/9 + tests/mcp.rs 18/18 (logs/gate_test_prov1.log).
asr (default features, whisper built) GREEN unit 26/26 (logs/gate_test2.log).

## Presets — 2026-12-27 (style library 73 → 134)
- `presets::all()` now returns **134** original presets (was 73). New wave lives in `engine/crates/vaakya-render/src/presets/more.rs`
  (child module of `presets.rs`, reuses its private helpers; called as `more::extend(&mut v)` at the end of `all()`).
  Existing ids unchanged (saved projects keep working).
- New `Group` variants (serde kebab-case ids → label): `rainbow` "Rainbow & colour blends", `sing-along` "Bold sing-along highlight"
  (bold word-highlight / read-along), `heritage` "Ancient & heritage", `cinematic` "Cinematic", `podcast` "Podcast & talk",
  `news` "News & bulletin". `Group::ALL` is now 15. Labels avoid competitor category words ("karaoke"/"gradient" are on FORBIDDEN_NAMES).
- Per group: Gen Z 11, Retro 8, Egyptian-inspired 9, Handwritten 10, Editorial 7, Minimal 9, Neon 10, Bold impact 9, Indic-first 21,
  Rainbow 7, Sing-along 7, Heritage 7, Cinematic 7, Podcast 6, News 6.
- Indic-friendly additions: Antakshari (Anek Devanagari), Samachar (Mukta), Sandstone Edict (Tiro Devanagari Hindi), Palm Leaf (Tiro Tamil),
  Peacock Sheen (Baloo 2), Mehndi Swirl (Kalam), Thiruvizha (Hind Madurai), Alpana (Hind Siliguri), Garba Night (Baloo Bhai 2),
  Dhol Beat (Baloo Paaji 2), Mysuru Silk (Baloo Tamma 2), Kathakali (Baloo Chettan 2). Every preset passes the 11-script tofu test.
- Fonts: all 95 families used are in `fonts/manifest.json` (199-family launch pack) with files on disk — re-checked after the trim.
- Clean-room: new `presets::FORBIDDEN_TOKENS` (brand/creator words: mrbeast, hormozi, tiktok, capcut, submagic, veed, opus clip,
  descript, captions.ai, ekdam, zyada, instagram, youtube, netflix) — substring-checked against id/name/description/tags and group labels,
  on top of the exact-match FORBIDDEN_NAMES check.
- New test file `tests/presets.rs`: ≥120 presets, unique ids + names, kebab-case ids, every group ≥5, clean-room names/tokens,
  every font (and fallback) listed in manifest.json with every file present + resolvable by FontDb, every preset renders a still PNG
  and paints pixels in a frame. `tests/render.rs` floor raised 60 → 120.
- Web: style gallery (`web/src/app/(app)/styles/page.tsx`) reads `/api/engine/styles` → engine `GET /v1/styles` live
  (`vaakya_render::style_cards` + `Group::ALL`), so no generated JSON to regenerate; new groups/presets appear automatically.
- Clippy (toolchain 1.100) lints fixed in vaakya-render so `-D warnings` passes: `is_multiple_of` (ass.rs, raster.rs), Paint struct init
  (raster.rs), `as_chunks_mut::<4>` (video.rs), and in tests: `as_chunks` (render.rs), SegmentParams struct init, `!any()` (timeline.rs).
server GREEN: unit 3/3, tests/api.rs 9/9, tests/byok.rs 7/7 (logs/gate_test2.log).
- Gate (logs/presets_gate4.log, CARGO_TARGET_DIR=/workspace/.cache/vaakya-target, -j2): `cargo fmt -p vaakya-render --check` OK;
  `cargo clippy -p vaakya-render --all-targets -- -D warnings` EXIT 0; `cargo test -p vaakya-render`: lib 5/5, tests/presets.rs 4/4,
  tests/render.rs 11/11, tests/timeline.rs 2/4 — the 2 failures are pre-existing and unrelated (HDR detection: the sandbox ffmpeg's
  HEVC test clip carries no color_transfer, so `m.hdr` is false / no "HDR" warning; same failures in logs/eng_all_test1.log, rs_test4.log).
  Font re-check at end: manifest.json has 199 families; every preset font present with files.
render: unit 5/5, presets 4/4, render 11/11, timeline 2/4 — 2 HDR failures: fixture HDR clip had no transfer/primaries on this ffmpeg 7.1.6 (libx265 VUI not tagged from -color_*); engine detection correct. Fixed fixture by passing colorprim/transfer/colormatrix via -x265-params (verified with ffprobe). Re-running timeline + clippy (logs/gate_test3.log).
render timeline GREEN 4/4 (HDR tonemap path now actually exercised by multitrack test; logs/gate_test3.log).

## 18:51 GMT — GATES SUMMARY
fmt --check rc 0; clippy --workspace --all-targets -D warnings rc 0 (logs/gate_test3.log, 0 warnings).
Tests: providers 11+16; core 40; mcp 9+18; asr(default, whisper) 26; server 3+9(api)+7(byok); render 5+4(presets)+11(render)+4(timeline). All doc-tests 0.
Fixed: removed unused ent()/Entitlements import (render tests/timeline.rs); cargo fmt (server tests/byok.rs); HDR fixture tagging (timeline.rs x265-params).
providers http.rs loopback-bypass verified with HTTP(S)_PROXY set and NO_PROXY unset — no test env workaround needed.
NOT TESTED: real paid providers (mock HTTP only), HTTPS/TLS to hosted providers, real proxy traversal for hosted hosts, vaakya-cli tests (not in scope; clippy only), asr non-default features.

## 2026-12-27 ~19:00 GMT — remote media (`media_url` in / `upload_url` out) for Workers + R2
Problem: Payload on Workers has no disk → cannot pass `media_path` or POST /v1/media from node:fs.
New `crates/vaakya-server/src/remote.rs` (ureq 3 + rustls, same as providers; no new crates in the lock):
- `fetch()`: streams `media_url` to `<media_root>/.fetch/<job>.<ext>`; cap = min(request `media_max_bytes`, `VAAKYA_FETCH_MAX_MB`
  default 50 GB); Content-Length pre-check + streamed limit; `VAAKYA_FETCH_TIMEOUT_SECS` (1800) whole-transfer, 20 s connect;
  content-type allow-list (video/*, audio/*, application/mp4, application/octet-stream, binary/octet-stream, empty); max 3 redirects;
  no proxy; no resume. `TempMedia` deletes on Drop; `.fetch/` wiped on AppState::start.
- SSRF: https only (http allowed with VAAKYA_ALLOW_PRIVATE_FETCH=1), no userinfo, literal/hostname pre-check at create time, and a
  `GuardedResolver` (ureq Resolver wrapper) refusing any non-public address at connect time on every hop (DNS-rebinding safe).
  Ranges: loopback, RFC1918, link-local/metadata, CGNAT, 0/8, 192.0.0/24, benchmarking, ≥240, broadcast, doc, multicast; v6 loopback,
  ULA, link-local, v4-mapped, NAT64 64:ff9b::/96, doc. Errors redact query strings (presign signatures).
- `upload()`: PUT with Content-Length (File body), 3 attempts (no retry on 4xx except 429), returns {key, bytes, content_type, etag}.
- Auth: middleware now inserts `Signed(bool)`; any request with media_url / upload_url / timeline_media must be HMAC-signed (403 otherwise).
- JobRequest: media_path now `#[serde(default)]`; + media_url, media_max_bytes, upload_url, upload_key, upload_content_type,
  upload_format (srt|srt_roman|vtt|ass|txt|json). Job: + upload, media_bytes. Upload failure → job stays Done, error_code upload_failed.
- RenderJobRequest: + media_url, media_max_bytes, timeline_media {src→url}, upload_url/key/content_type. RenderJob: + error_code,
  upload, media_bytes. `resolve_timeline(root, tl, fetched)` gained the fetched-map arg. /v1/probe accepts media_url (sync).
- Config: + `fetch: FetchConfig` (main.rs from env; tests use Default). Web contract: docs/ENGINE_REMOTE_MEDIA.md (web/ NOT edited).
- Tests: tests/remote.rs (axum mock object store on 127.0.0.1, allow_private=true; SSRF test with it false) + 4 unit tests in remote.rs.
