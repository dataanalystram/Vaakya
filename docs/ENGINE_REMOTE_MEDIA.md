# Engine remote media: `media_url` in, `upload_url` out

Status (2026-12-27): **engine side implemented and tested** (`engine/crates/vaakya-server/src/remote.rs`,
tests in `engine/crates/vaakya-server/tests/remote.rs` against a local mock object store).
**Web side not changed yet** — `web/` was being edited by another agent. This file is the contract the web
app must follow; nothing below has run against real R2 or a real Worker.

## Why

On Cloudflare Workers the Payload app has no disk, so it cannot `POST /v1/media` a file it read with
`node:fs` and cannot pass a `media_path`. Instead the app gives the engine short-lived presigned R2 URLs:
a **GET** URL for the input and, optionally, a **PUT** URL for the output. Media bytes never pass through
the Worker (Workers' request body limit is 100 MB on Free/Pro; plan uploads go up to 50 GB).

## Rules that apply to every request below

1. **HMAC-signed requests only.** Any request that contains `media_url`, `upload_url` or `timeline_media`
   must carry `x-vaakya-ts` + `x-vaakya-sig` (scheme in `engine/crates/vaakya-server/src/sign.rs`; the app
   already signs in `web/src/lib/engine.ts`). With plain `Authorization: Bearer` the engine answers
   **403** `media_url / upload_url requests must be HMAC-signed`.
2. **https only.** `http://`, `user:pass@` URLs, and hosts that are or resolve to loopback, private
   (10/8, 172.16/12, 192.168/16), link-local (169.254/16, incl. cloud metadata), CGNAT (100.64/10), IPv6
   ULA/link-local/loopback, NAT64, multicast or reserved addresses are refused (`media_url_blocked` /
   `media_url_invalid`). The address check runs again at connect time on every redirect hop (max 3), so
   DNS rebinding does not get round it. Dev/test only: `VAAKYA_ALLOW_PRIVATE_FETCH=1` on the engine allows
   private addresses and plain http (e.g. `wrangler dev` / MinIO on localhost). Never set it in production.
3. **Send `media_path` or `media_url`, never both** (400).
4. **Presign lifetimes.** Jobs are queued; the GET URL must still be valid when a worker picks the job up
   and the PUT URL when the render finishes. Suggested: GET **6 h**, PUT **24 h** (R2 allows up to 7 days).
   An expired URL gives `media_fetch_failed` (“HTTP 403 … expired”) or `upload_failed`. Jobs that were
   running when the engine restarted are re-run and download again from byte 0 (no resume).
5. **Secrets.** The engine never prints a URL's query string (signature) in errors; it shows
   `scheme://host/path` only. It does keep the request (with URLs) in its job JSON on disk so crash
   recovery can re-run the job, and `GET /v1/jobs/{id}` / `GET /v1/renders/{id}` return the request —
   short presign lifetimes keep that exposure small.
6. **Temp files** live in `<VAAKYA_MEDIA_ROOT>/.fetch/` and are deleted when the job ends (done or failed),
   after a probe, and on engine start.

## Engine settings (env)

| Var | Default | Meaning |
|---|---|---|
| `VAAKYA_FETCH_MAX_MB` | 51200 (50 GB, largest plan) | Hard ceiling per job; the request's `media_max_bytes` is clamped to it |
| `VAAKYA_FETCH_TIMEOUT_SECS` | 1800 | Whole-transfer timeout for one download or one upload (connect: 20 s) |
| `VAAKYA_ALLOW_PRIVATE_FETCH` | unset | `1` = allow private/loopback targets and http (dev/tests only) |

No HTTP proxy is used for these transfers (`HTTPS_PROXY` is ignored here on purpose).

## 1. Transcription job — `POST /v1/jobs`

Today (local): `{ "account", "media_path": "uploads/<uuid>.wav", ... }`. On Workers send instead:

```jsonc
{
  "account": "acc_123",
  "media_url": "https://<account_id>.r2.cloudflarestorage.com/vaakya-media/media/acc_123/p_9/audio.wav?X-Amz-Algorithm=…&X-Amz-Signature=…",
  "media_max_bytes": 4294967296,          // plan max_upload_gb × 2^30 from deploy/plan_limits.json (optional; engine ceiling applies)

  // optional: also store a caption file in R2
  "upload_url": "https://<account_id>.r2.cloudflarestorage.com/vaakya-media/captions/acc_123/p_9/job.srt?X-Amz-…",
  "upload_key": "captions/acc_123/p_9/job.srt",   // echoed back; send it (see "keys" below)
  "upload_format": "srt",                        // srt (default) | srt_roman | vtt | ass | txt | json (whole JobResult)
  "upload_content_type": "application/x-subrip", // only if the PUT was presigned with a Content-Type; must match exactly

  // unchanged fields
  "language": "hi", "script": "...", "roman": {...}, "segment": {...}, "trim": {...},
  "quota": {...}, "idempotency_key": "...", "provider": {...}, "providers": [...], "routing": {...}
}
```

`media_path` becomes optional (omit it or send `""`). Response is unchanged: `202 {"id","status":"queued"}`,
or `200 {..., "deduplicated": true}` for a repeated `idempotency_key`. Up-front validation failures are
`400 {"error", "code"}`.

`GET /v1/jobs/{id}` gains:

```jsonc
{
  "status": "done",
  "result": { ... unchanged: transcript, srt, vtt, ass, cues, usage, ... },
  "media_bytes": 1923845,                       // bytes downloaded from media_url
  "upload": {                                   // null when no upload_url (or the upload failed)
    "key": "captions/acc_123/p_9/job.srt",
    "bytes": 2841,
    "content_type": "application/x-subrip",
    "etag": "\"9b2cf535f27731c974343645a3985328\""
  },
  "error": null, "error_code": null
}
```

**Upload failure does not fail the job**: the transcript was produced and metered, so the job is
`status: "done"` with `error_code: "upload_failed"` and the full `result`. The app should save the
result from the response and, if it needs the file in R2, write it itself or re-presign and retry.

Default content types by format: srt `application/x-subrip`, vtt `text/vtt; charset=utf-8`,
ass `text/x-ssa; charset=utf-8`, txt `text/plain; charset=utf-8`, json `application/json`.

## 2. Render job — `POST /v1/renders` and `POST /v1/timeline/renders`

Single-media burn-in / captions-only:

```jsonc
{
  "account": "acc_123",
  "media_url": "https://…/vaakya-media/media/acc_123/p_9/source.mp4?X-Amz-…",   // instead of media_path
  "media_max_bytes": 4294967296,
  "words": [...], "preset": "…", "output": "mp4", "resolution": 1080, "fps": 30,
  "entitlements": {"max_height": 1080, "max_fps": 30, "watermark": false},

  "upload_url": "https://…/vaakya-media/renders/acc_123/p_9/r_1.mp4?X-Amz-…",
  "upload_key": "renders/acc_123/p_9/r_1.mp4",
  "upload_content_type": "video/mp4"          // optional; default from the output extension
}
```

Multi-track editor export — clip `src` values become **names** mapped to URLs:

```jsonc
{
  "account": "acc_123",
  "timeline": { "tracks": [ { "kind": "video", "clips": [ { "src": "clip:a", "in": 0, "out": 4.2 },
                                                          { "src": "clip:b", "in": 1, "out": 3 } ] },
                            { "kind": "audio", "clips": [ { "src": "music:1", "start": 0 } ] } ] },
  "timeline_media": {
    "clip:a":  "https://…/media/acc_123/p_9/a.mp4?X-Amz-…",
    "clip:b":  "https://…/media/acc_123/p_9/b.mov?X-Amz-…",
    "music:1": "https://…/media/acc_123/music/1.mp3?X-Amz-…"
  },
  "media_max_bytes": 4294967296,            // ONE budget shared by all downloads of the job
  "export": {...}, "entitlements": {...},
  "upload_url": "https://…/renders/acc_123/p_9/r_2.webm?X-Amz-…",
  "upload_key": "renders/acc_123/p_9/r_2.webm"
}
```

A clip whose `src` is not a key of `timeline_media` is still resolved under the engine's media root (local
deployments keep working; mixing is allowed). Every URL is downloaded before rendering starts.

`GET /v1/renders/{id}` gains `media_bytes`, `upload` (same shape as above) and `error_code`
(`render_failed`, the fetch codes below, or `upload_failed`). As with jobs, a failed upload leaves the
render `done` with `error_code: "upload_failed"`; the file is still downloadable from
`GET /v1/renders/{id}/file`. Default content types: mp4 `video/mp4`, mov `video/quicktime`, webm `video/webm`.

## 3. Probe — `POST /v1/probe`

```json
{ "media_url": "https://…?X-Amz-…", "media_max_bytes": 4294967296 }
```

Synchronous: the engine downloads the whole object, runs ffprobe and deletes it, so use it for files of a
reasonable size or skip it on Workers (the transcription job already reports media problems). Fetch
failures answer with `{error, code}` and: 400 (`media_url_invalid`, `media_url_blocked`), 413
(`media_too_large`), 422 (`media_bad_type`, or an unusable file), 504 (`media_fetch_timeout`),
502 (`media_fetch_failed`).

## Error codes (`error_code` on the job / render, `code` on 4xx/5xx bodies)

| code | meaning | what the app should do |
|---|---|---|
| `media_url_invalid` | not https, bad URL, user:pass in URL | bug in the app |
| `media_url_blocked` | host is / resolves to a private, loopback or link-local address | bug or misconfigured bucket host |
| `media_fetch_failed` | non-2xx from R2 (403 = expired/wrong signature, 404 = missing key), connection error, empty body | re-presign and resubmit with a new idempotency key |
| `media_fetch_timeout` | transfer exceeded `VAAKYA_FETCH_TIMEOUT_SECS` | retry later |
| `media_too_large` | `Content-Length` or streamed size above the cap | tell the user their plan limit |
| `media_bad_type` | `Content-Type` is not `video/*`, `audio/*`, `application/mp4`, `application/octet-stream`, `binary/octet-stream` or empty (HTML/JSON/XML error pages are refused) | store objects with the right type on upload |
| `upload_failed` | PUT got non-2xx (4xx is not retried; 5xx/429/network retried 3× with 1 s / 3 s back-off) | keep the inline result; re-presign if needed |

## Object keys

`upload.key` is `upload_key` when sent. Without it the engine reports the URL path, which for R2's
path-style presigned URLs **includes the bucket name** (`vaakya-media/renders/...`). Always send
`upload_key`.

## Presigning on the Worker (sketch for the web change)

R2's S3 API with SigV4 query signing (e.g. `aws4fetch` `AwsClient.sign(url, { method, aws: { signQuery: true } })`
or `@aws-sdk/s3-request-presigner`), endpoint `https://<account_id>.r2.cloudflarestorage.com`, region `auto`,
credentials `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY` (see DEPLOY_CLOUDFLARE.md → Secrets). For a PUT,
either do not sign `Content-Type`, or sign it and send the same value as `upload_content_type`. The engine
sends `Content-Length` (no chunked encoding), which R2 requires for a single PUT. Single PUT is limited to
5 GB by R2 — renders above that would need multipart, which the engine does not do yet.

Places in `web/` that need the change (not edited): `web/src/lib/transcribe.ts` (reads the upload with
`node:fs` and calls `/v1/media` → send `media_url` instead), `web/src/lib/engine.ts` (`media_path` types at
lines ~50/63, `probe()`; add `media_url`, `media_max_bytes`, `upload_*`, `timeline_media`, and read
`upload` / `media_bytes` / `error_code` from job and render responses), plus wherever editor exports build
`timeline.tracks[].clips[].src`.

## Not done / limits

- Not run against real R2, real TLS to R2, or a deployed Worker/Container — mock HTTP on 127.0.0.1 only.
- No resume of interrupted downloads; no multipart upload (single PUT ≤ 5 GB on R2).
- `/v1/media` (raw body upload) and `media_path` still work for local/VPS deployments.
