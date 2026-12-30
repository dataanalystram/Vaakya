# Vaakya MCP server

`vaakya-mcp` lets Claude (Desktop, Code) and other Model Context Protocol clients work on your Vaakya
projects: import a video, generate captions in Indian languages, fix words, pick a style, Auto Trim,
edit the timeline and export.

* Protocol: MCP **2025-06-18** (JSON-RPC 2.0). Also answers clients that ask for 2025-03-26 / 2024-11-05.
* Transports: **stdio** (local binary) and **Streamable HTTP** (`POST /mcp`, JSON responses; `DELETE /mcp`
  ends a session; `GET /mcp` returns 405 because the server never pushes messages).
* Source: `engine/crates/vaakya-mcp` (Rust). Binary: `vaakya-mcp`.

How it works: the MCP server never talks to the engine directly. Every tool calls the Vaakya app API
(`<your app>/api/...`, Payload) with **your personal API key**. The app checks the key, applies your
plan (minutes, export formats, the 1080p/30 fps cloud-export cap) and forwards engine work.

## 1. Create your personal API key

1. Sign in to Vaakya and open **Settings → API keys**.
2. Click **Create key**, name it (for example "Claude") and copy it. It looks like
   `vk_1a2b3c4d5e6f_…` and is shown **once** (only a hash is stored).
3. Revoke it there any time; revoked keys stop working immediately.

Plan rules (from `deploy/plan_limits.json`, `mcp_access`):

| Plan | Access with a key |
|------|-------------------|
| Free | **read-only**: list projects, read captions (JSON), styles, fonts, minutes. Anything that changes or spends (transcribe, edit, style, timeline, export, SRT download) is refused with an upgrade message. |
| Creator / Pro / Studio | full |

If your Settings page has no API keys section yet, the same thing is available from the app's API
while signed in: `POST /api/keys` with `{"name":"Claude"}` returns `{ "key": "vk_…" }`;
`GET /api/keys` lists keys; `DELETE /api/keys/<id>` revokes one.

Treat the key like a password: anyone with it can use your minutes.

## 2. Build or download the binary

```sh
cd engine
cargo build --release -p vaakya-mcp
# → target/release/vaakya-mcp   (no ffmpeg, whisper or GPU needed; it is only an API client)
```

`vaakya-mcp --help` prints usage. Environment:

| Variable | Used by | Meaning |
|----------|---------|---------|
| `VAAKYA_API_URL` | both | Your Vaakya app URL, e.g. `https://app.example.com` (`/api` is added; a URL already ending in `/api` is kept). Required. |
| `VAAKYA_API_KEY` | stdio | Your personal API key. HTTP clients send their own key per request instead. |
| `VAAKYA_MCP_BIND` | http | Listen address, default `127.0.0.1:8787` (or `--bind`). |
| `VAAKYA_MCP_ALLOWED_ORIGINS` | http | Comma-separated browser `Origin`s to accept (e.g. `https://claude.ai`). Requests that carry any other `Origin` are refused (DNS-rebinding protection). Requests without `Origin` (desktop/CLI clients) are accepted. |
| `VAAKYA_MCP_MAX_DOWNLOAD_MB` | both | Size cap for `create_project_from_url` (default 2048). Your plan's per-file and storage limits still apply. |
| `VAAKYA_MCP_ALLOW_PRIVATE_URLS` | both | `1` allows importing from private/loopback addresses. Development only; keep it off on servers. |

## 3. Claude Desktop

### Local (stdio binary) — recommended

Edit `claude_desktop_config.json` (Claude Desktop → Settings → Developer → Edit Config;
macOS `~/Library/Application Support/Claude/`, Windows `%APPDATA%\Claude\`):

```json
{
  "mcpServers": {
    "vaakya": {
      "command": "/absolute/path/to/vaakya-mcp",
      "args": ["stdio"],
      "env": {
        "VAAKYA_API_URL": "https://app.example.com",
        "VAAKYA_API_KEY": "vk_xxxxxxxxxxxx_your-secret"
      }
    }
  }
}
```

Restart Claude Desktop. "vaakya" appears under the tools (hammer/connectors) menu.

### Remote (Streamable HTTP server)

Run the HTTP transport somewhere reachable (behind HTTPS):

```sh
VAAKYA_API_URL=https://app.example.com vaakya-mcp http --bind 0.0.0.0:8787
# endpoint: https://mcp.example.com/mcp   (put a TLS proxy in front)
```

This server authenticates with `Authorization: Bearer <personal API key>`. Claude Desktop's built-in
"custom connector" dialog only supports OAuth sign-in, which this server does **not** implement yet, so
connect through the community `mcp-remote` bridge (needs Node.js), which forwards a header:

```json
{
  "mcpServers": {
    "vaakya-remote": {
      "command": "npx",
      "args": ["-y", "mcp-remote", "https://mcp.example.com/mcp", "--header", "Authorization:${VAAKYA_AUTH}"],
      "env": { "VAAKYA_AUTH": "Bearer vk_xxxxxxxxxxxx_your-secret" }
    }
  }
}
```

(The header value goes through an env variable because some Claude Desktop versions mangle spaces in args.)

## 4. Claude Code

Local binary:

```sh
claude mcp add --transport stdio vaakya \
  --env VAAKYA_API_URL=https://app.example.com \
  --env VAAKYA_API_KEY=vk_xxxxxxxxxxxx_your-secret \
  -- /absolute/path/to/vaakya-mcp stdio
```

Remote HTTP server:

```sh
claude mcp add --transport http vaakya https://mcp.example.com/mcp \
  --header "Authorization: Bearer vk_xxxxxxxxxxxx_your-secret"
```

Check with `claude mcp list` or `/mcp` inside Claude Code.

## 5. Other MCP clients

* **stdio**: run `vaakya-mcp stdio` with `VAAKYA_API_URL` and `VAAKYA_API_KEY` set. One JSON-RPC message
  per line on stdin/stdout; logs go to stderr (the key is never logged).
* **Streamable HTTP**: `POST https://mcp.example.com/mcp`
  * headers: `Authorization: Bearer vk_…`, `Content-Type: application/json`,
    `Accept: application/json, text/event-stream`
  * the `initialize` response carries `Mcp-Session-Id`; send it (and `MCP-Protocol-Version: 2025-06-18`)
    on every later request. A session only accepts the key that opened it.
  * status codes: 401 missing/invalid key (checked against the Vaakya API at `initialize`),
    400 missing session / bad protocol version / batch / invalid message, 403 disallowed Origin or a
    different key, 404 unknown or expired session (re-initialize), 202 for notifications.
  * JSON-RPC batches are rejected (removed in 2025-06-18).

```sh
curl -si https://mcp.example.com/mcp \
  -H "Authorization: Bearer $VAAKYA_KEY" -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"curl","version":"1"}}}'
```

## 6. What Claude can do

Tools (each returns `structuredContent` plus a text copy; failures come back as `isError: true` with
the app's own message — nothing is ever invented):

| Tool | What it does | App API used |
|------|--------------|--------------|
| `get_minutes` | plan, captioning minutes, cloud-export minutes, storage | `GET /api/me/summary` |
| `list_projects` | your projects, newest first, optional title search | `GET /api/projects` |
| `get_project` | status, language, style, word count, Auto Trim cuts, timeline lanes/clip ids, exports; refreshes a running transcription | `GET /api/projects/:id`, `POST …/sync` |
| `create_project_from_url` | downloads a **direct** media link, uploads it in parts to your storage, creates a project, optionally starts captions | `POST /api/media-uploads`, parts, `…/complete`, `POST /api/projects` |
| `transcribe` | `language`, `script` native/roman, `auto_trim`, optional wait | `PATCH /api/projects/:id`, `POST /api/engine/projects/:id/transcribe` |
| `get_captions` | words with index+timing (json) or SRT/VTT/ASS/TXT (native or roman) | project words / `POST …/export-captions` |
| `edit_caption_words` | replace/delete/insert words, optional `expect` guard; all-or-nothing | `PATCH /api/projects/:id` (`words`) |
| `set_style` | caption preset, overrides (merge-patch), font — validated against the catalogue | `GET /api/engine/styles`, `/fonts`, `PATCH` project |
| `list_styles`, `search_fonts` | caption style presets; fonts by name/script | `GET /api/engine/styles`, `/fonts` |
| `auto_trim` | `preview` the planned cuts; `apply` (all or `cut_ids`), `restore_ids`; plans from the existing transcript when there is no plan yet (`replan` to redo), no extra minutes | project `trimPlan`, `POST …/trim-plan`, `POST …/trim-toggle` |
| `timeline_add_clip` / `_add_music` / `_add_text` | add video (from another project or upload), built-in library music or an upload, text overlays | `PATCH` project `timeline` |
| `timeline_split` / `_trim` / `_speed` / `_volume` | split at a time, set in/out (or text start/end), speed 0.25–4, clip volume or mute a lane | `PATCH` project `timeline` |
| `export` | mp4/mov/webm/ProRes/audio, resolution, fps, quality; idempotent retries | `POST /api/engine/projects/:id/render` |
| `get_export_status` | queued/running/done/failed, final size/fps, what your plan clamped, download URL | `GET …/renders/:rid` |

Resources: `vaakya://projects/{project_id}/captions.srt` (listed for finished projects).
Prompts: `caption_video` (url, language?, style?) and `proofread_captions` (project_id, glossary?).

Good to know:

* Transcribing spends captioning minutes and exporting spends cloud-export minutes; Claude is told to
  ask you first. Cloud exports are capped at 1080p 30 fps; higher requests are clamped (the status says so).
  4K/60 fps exports run in the desktop app.
* `create_project_from_url` needs a direct file link. Page links (YouTube, Instagram, Drive viewer pages)
  are refused, as are links to private/local network addresses.
* `transcribe(translate_to=…)` is part of the schema but the Vaakya API has no translation yet: the tool
  says so and starts nothing (no minutes used).
* The download URL from `get_export_status` needs the same `Authorization` header; or download the
  file from the project in the app.

## 7. Security notes

* The key is only sent to `VAAKYA_API_URL` (never to links you import; presigned storage uploads carry no key).
* HTTP sessions are bound to the key that opened them, expire after 12 h idle, and are capped in number.
* Imports: http(s) only, every redirect hop re-checked against private/loopback/link-local/CGNAT/ULA
  ranges, size-capped, HTML refused. (DNS is resolved separately from the download, so a hostile DNS
  server could still race the check; run the HTTP transport with outbound egress rules in production.)
* Request bodies over 1 MiB are refused on HTTP.

## 8. Tests

`cargo test -p vaakya-mcp` runs the protocol handshake, `tools/list`, every tool against a local mock
of the Vaakya API (axum), auth failures (bad key, read-only key), resources/prompts, the stdio binary
and the Streamable HTTP transport. Not covered: a real Claude client and the real Payload app (see
the NOT TESTED list in reports/MCP_NOTES.md).
