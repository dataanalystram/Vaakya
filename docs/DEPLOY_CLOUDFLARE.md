# Deploying Vaakya on Cloudflare

## Marketing site

The marketing site is not a separate deployment. It lives inside the same Next.js + Payload app
(`web/src/app/(site)/**`), so it ships with the app Worker (OpenNext for Cloudflare, `@opennextjs/cloudflare`)
and reads its content from the same database (D1 binding `D1` in production) and media from R2 (binding `R2`,
collection `site-media`) when R2 is enabled. There is no extra Worker, Pages project or build step for it.

**Routes it owns:** `/`, `/pricing`, `/features`, `/use-your-own-ai` (+ `/use-your-own-ai/<provider>`),
`/languages` (+ `/languages/<slug>`, 16 Indian + 5 world-language pages), `/blog/**`, `/changelog`, `/legal/**`,
`/hi` (and `/<locale>/<slug>` for any published translation), `/preview`, `/exit-preview`, `/robots.txt`,
`/sitemap.xml`. It links to app routes `/sign-in` and `/sign-up?plan=<slug>&lang=<iso>`.

**Environment variables (Worker secrets / vars):**

| Name | Required | What it does |
|---|---|---|
| `NEXT_PUBLIC_SITE_URL` | yes | Public origin used for canonical URLs, hreflang, sitemap and OG images, e.g. `https://vaakya.pages.dev`. Falls back to the `site-settings` global `siteUrl`. Set it at **build** time too (it is inlined). |
| `PAYLOAD_SECRET` | yes | Shared with the app. Also used for preview links if `PREVIEW_SECRET` is unset. |
| `PREVIEW_SECRET` | recommended | Separate secret for draft preview (`/preview?path=…&secret=…`). |
| `NEXT_PUBLIC_SERVER_URL` | optional | Origin for Payload live preview in the admin; defaults to the site URL. |
| `SITE_IMAGES_UNOPTIMIZED` | optional | `1` serves `site-media` images as-is (use on Workers if image optimisation is not configured). |
| `SITE_MEDIA_DIR` | local only | Disk folder for `site-media` uploads when R2 is not bound. |

**Content and caching:**

- Pages are rendered on request and cached with ISR (`revalidate = 3600`). Publishing, unpublishing or deleting a
  page, post, language page, provider, legal page or global in the admin calls `revalidatePath` for the affected
  URLs and `/sitemap.xml`, so edits appear without a redeploy. OpenNext needs its incremental cache configured
  (R2 or KV) for ISR to persist between Worker instances; without one, pages are re-rendered per instance.
- Starter content: run the seed once against the production database after migrations
  (`PAYLOAD_DB=d1 payload run tests/site/seed-all.ts`). The seed is idempotent and updates content in place.
- Drafts never appear publicly; `/preview` requires the secret and only accepts same-site paths.
- `seo-defaults → robots.allowIndexing = false` turns the whole site to `noindex` and empties the sitemap — use it
  on preview/staging deployments.

**After deploying, check:** `/`, `/pricing`, `/use-your-own-ai`, `/sitemap.xml`, `/robots.txt` return 200; the
sitemap URLs use the production origin; `/plans` redirects (308) to `/pricing`.

Status: the marketing site has been tested with a local production build (`next build` + `next start`, SQLite).
It has **not** yet been deployed to Cloudflare or tested on D1/R2/Workers.

---

> ## ⚠ Status: not yet deployed or tested
> Everything below (App, Engine, R2, D1, secrets) was written on 2026-12-27 from the code and the
> account state in `deploy/cloudflare.json`. **None of it has been deployed to Cloudflare or run on
> D1 / R2 / Workers / Containers yet.** The app has only been tested locally (Node, SQLite) and the
> engine only on a Linux dev box. Treat the commands as a checklist to verify, not a proven runbook.
>
> Known gaps found while writing this (fix before a real launch):
> 1. **R2 is not enabled** on the account, so there is no production media storage yet; Payload falls back
>    to local disk, which does not persist on Workers.
> 2. **Media hand-off app → engine on Workers is not implemented.** `web/src/lib/transcribe.ts` reads the
>    upload from local disk (`node:fs`) and POSTs it to the engine (`/v1/media`). On Workers there is no disk:
>    the engine needs to pull the object from R2 (presigned GET) or the app must stream it from R2. The engine
>    has no R2/URL fetch route today.
> 3. No Payload migrations are committed (`web/src/migrations/` does not exist); D1 needs them (see D1 below).
> 4. `sharp` is listed in web dependencies but is a native module and cannot run on Workers. payload.config.ts
>    does not pass it to Payload, so it should be tree-shaken out; confirm the OpenNext bundle builds without it.
> 5. `@opennextjs/cloudflare` and `wrangler` are in `package.json`/lockfile but were not present in
>    `web/node_modules` at the time of writing — run `pnpm install` first.

## Overview

| Piece | Runs on | Talks to |
|---|---|---|
| **App** — Next.js 16 + Payload 3.97 (`web/`): marketing site, app UI, admin, `/api/**`, webhooks | Cloudflare Worker via OpenNext (`@opennextjs/cloudflare`) | D1 (`D1`), R2 (`R2`, pending), engine over HTTPS (signed) |
| **Engine** — Rust axum server `vaakya-server` (`engine/`): ASR (whisper.cpp, IndicConformer/ONNX), transliteration, caption render, ffmpeg export | A Linux VM or container: Hetzner / Fly.io / any VPS, or **Cloudflare Containers**. **Not Workers** (native code, ffmpeg, GB-sized models, long CPU jobs) | its own disk (models, fonts, media, renders) |
| **MCP server** — `vaakya-mcp` | User's machine (stdio) or the engine host (HTTP `/mcp`) | the **App** API with the user's personal API key (never the engine) |

Wrangler sub-command flags below follow wrangler 4.x docs; run `npx wrangler <cmd> --help` to confirm before use.

Config files: `deploy/wrangler.toml` (Worker), `web/open-next.config.ts` (OpenNext), `deploy/.env.example`
(every env var), `deploy/cloudflare.json` (account ids), `deploy/plan_limits.json` (plans, seeded into Payload).

## Prerequisites

- Node 22.23.5+ (see `web/package.json` engines) and pnpm 9–12.
- Cloudflare account `07828d76375451707881812c2d47bf62`. For CLI auth use an **API token** scoped to
  Workers Scripts, D1, R2, Workers KV (Edit) — export `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
  (The Global API Key in the Hark vault also works but should not be used for CI.) Never commit either.
- Workers **Paid** plan is recommended: the Payload + Next bundle is likely above the Free plan's compressed
  Worker size limit, and Containers require Paid. Verify the bundle size after `build` before choosing.

## App (Payload on Workers)

### 1. Install and configure
```sh
cd web
pnpm install
cp ../deploy/wrangler.toml ./wrangler.toml        # wrangler, OpenNext and payload.config.ts read ./wrangler.toml
# edit wrangler.toml [vars]: APP_URL, NEXT_PUBLIC_SITE_URL, VAAKYA_ENGINE_URL (real origins)
```

### 2. D1 (database `vaakya-db`, id `9ec9ec0b-d501-46cb-b512-b914f3bd05cd`, binding `D1`)
The database already exists. Payload owns the schema; use **Payload migrations**, not `wrangler d1 migrations`.
```sh
# one-time, locally: generate the initial migration from the collections (writes src/migrations/*)
PAYLOAD_DB=d1 pnpm payload migrate:create initial
git add src/migrations                               # commit migrations; never edit applied ones

# apply to the REMOTE D1 (platform proxy with remote bindings)
PAYLOAD_DB=d1 PAYLOAD_CLOUDFLARE_REMOTE=true pnpm payload migrate
PAYLOAD_DB=d1 PAYLOAD_CLOUDFLARE_REMOTE=true pnpm payload migrate:status

# seed plans + marketing content once (idempotent)
PAYLOAD_DB=d1 PAYLOAD_CLOUDFLARE_REMOTE=true pnpm payload run tests/site/seed-all.ts

# inspect / back up
npx wrangler d1 execute vaakya-db --remote --command "select name from sqlite_master where type='table'"
npx wrangler d1 export vaakya-db --remote --output=backup-$(date +%F).sql
```
After every schema change: `migrate:create <name>` locally → commit → `migrate` against remote **before**
deploying the Worker that needs it. D1 Time Travel (point-in-time restore) is the rollback path:
`npx wrangler d1 time-travel restore vaakya-db --timestamp=<ISO>`.

### 3. Secrets (by name only)
```sh
for s in PAYLOAD_SECRET BYOK_KEK TURNSTILE_SECRET VAAKYA_ENGINE_TOKEN PREVIEW_SECRET \
         EMAIL_API_KEY EMAIL_FROM RAZORPAY_WEBHOOK_SECRET; do npx wrangler secret put $s; done
# optional: GOOGLE_CLIENT_ID GOOGLE_CLIENT_SECRET STRIPE_WEBHOOK_SECRET BYOK_KEK_OLD
# after R2 is enabled: R2_ACCESS_KEY_ID R2_SECRET_ACCESS_KEY
npx wrangler secret list
```
Generate values with `openssl rand -hex 32` (PAYLOAD_SECRET, PREVIEW_SECRET, VAAKYA_ENGINE_TOKEN) and
`openssl rand -base64 32` (BYOK_KEK, must decode to exactly 32 bytes). `TURNSTILE_SECRET` comes from the
Cloudflare API (`GET /accounts/{id}/challenges/widgets/0x4AAAAAAG-zjCiidFI87o46`) or the Turnstile dashboard.
Keep a copy of `BYOK_KEK` in a password manager: losing it makes every stored user AI key unreadable.
For local `wrangler dev`/`preview`, put the same names in `web/.dev.vars` (git-ignored).

### 4. Build, preview, deploy
```sh
export NEXT_PUBLIC_SITE_URL=https://<your-origin>            # inlined at build time
export NEXT_PUBLIC_TURNSTILE_SITE_KEY=0x4AAAAAAG-zjCiidFI87o46
pnpm exec opennextjs-cloudflare build                          # runs next build, writes .open-next/
pnpm exec opennextjs-cloudflare preview                        # local workerd with the wrangler.toml bindings
pnpm exec opennextjs-cloudflare deploy                         # uploads the Worker + static assets
npx wrangler tail vaakya                                       # live logs
```
Turnstile: add the production hostname to the widget's domains (currently `localhost`, `vaakya.pages.dev`);
`vaakya.workers.dev` / your custom domain must be added or the widget fails.

### 5. After deploying, check
`/`, `/pricing`, `/sitemap.xml`, `/robots.txt` → 200; `/sign-up` shows the Turnstile widget; sign-up email
arrives; `/admin` loads; `/api/health` (or any API route) answers; Razorpay test webhook to
`/api/webhooks/razorpay` verifies. Then the marketing-site checks listed above.

## R2 (enable — currently pending)

R2 must be switched on once per account in the dashboard (it needs the payment method on file even though the
first 10 GB-month is free). Steps:

1. Dashboard → **R2 Object Storage** → **Enable R2** / purchase the (free-tier) plan.
2. Create buckets:
   ```sh
   npx wrangler r2 bucket create vaakya-media
   npx wrangler r2 bucket create vaakya-next-cache        # optional, OpenNext ISR cache
   ```
3. Lifecycle (from `plan_limits.json`: abort incomplete multipart uploads after 1 day):
   ```sh
   npx wrangler r2 bucket lifecycle add vaakya-media abort-mpu --abort-multipart-days 1
   ```
   Retention deletes (3/7 days by plan) are done by the app, not a blanket bucket rule.
4. CORS for presigned browser uploads (PUT parts, read ETag):
   ```json
   [{"AllowedOrigins":["https://<your-origin>"],"AllowedMethods":["PUT","GET","HEAD"],
     "AllowedHeaders":["*"],"ExposeHeaders":["ETag"],"MaxAgeSeconds":3600}]
   ```
   `npx wrangler r2 bucket cors set vaakya-media --file cors.json`
5. R2 → **Manage API tokens** → create an **Object Read & Write** token for `vaakya-media`; set
   `R2_ACCESS_KEY_ID` / `R2_SECRET_ACCESS_KEY` as Worker secrets and `R2_ACCOUNT_ID` / `R2_BUCKET` in `[vars]`.
6. Uncomment the `[[r2_buckets]]` block(s) in `deploy/wrangler.toml` (and `incrementalCache` in
   `web/open-next.config.ts` if using the cache bucket), copy to `web/`, rebuild and deploy.
7. Update `deploy/cloudflare.json` → `"r2"` with the bucket names and date enabled.

Uploads never pass through the Worker (100 MB request-body limit): the browser PUTs 64 MiB parts straight to
R2 with presigned URLs (`web/src/lib/uploads.ts`, `web/src/lib/s3.ts`). **This path has not been tested against
real R2.**

## Engine (Rust axum — VPS / container, not Workers)

`vaakya-server` is a long-running native binary: whisper.cpp (via `whisper-rs`), ONNX Runtime 1.32 for
IndicConformer, ffmpeg/ffprobe for probe/export, the font pack, and ~0.2–1.5 GB models per ASR route. It cannot
run on Workers. Pick one:

| Option | Notes |
|---|---|
| **Hetzner Cloud / any VPS** (simplest, cheapest per core) | e.g. an ARM (CAX) or x86 box with ≥4 GB RAM (IndicConformer alone needs ~1.4 GB while loaded). systemd unit + Caddy/nginx for TLS, or Cloudflare Tunnel so the engine has no public port. |
| **Fly.io** | Dockerfile + `fly.toml`, a volume for `/data`, `fly secrets set VAAKYA_ENGINE_TOKEN=…`. Machines can stop when idle; first job after a cold start pays model-load time. |
| **Cloudflare Containers** | Keeps everything on Cloudflare: a small Worker routes to a container instance built from the same Dockerfile. Requires Workers Paid; check current instance sizes/limits and image architecture requirements in Cloudflare's docs before relying on it (models are large; disk is ephemeral, so models must be baked into the image or fetched on start). |

### Security: signed requests
- App and engine share `VAAKYA_ENGINE_TOKEN` (≥16 chars; the engine refuses to start without it).
- Every app → engine call carries `x-vaakya-ts` (unix seconds) and
  `x-vaakya-sig = hex(HMAC_SHA256(token, "v1\n{ts}\n{METHOD}\n{path?query}\n{hex(SHA256(body))}"))`
  (`web/src/lib/engine.ts`, `engine/crates/vaakya-server/src/sign.rs`). Expired timestamps are rejected and the
  body hash binds the signature to the payload.
- Set **`VAAKYA_REQUIRE_SIGNED=1`** in production: then the `Authorization: Bearer <token>` fallback is refused.
- Only `/health` is unauthenticated. Still put the engine behind TLS, and ideally make it reachable only from
  Cloudflare (Cloudflare Tunnel, or firewall to Cloudflare IP ranges).

### Build and run (container)
Example Dockerfile (not yet in the repo; untested):
```dockerfile
FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y cmake clang libclang-dev pkg-config
WORKDIR /src
COPY engine/ engine/
RUN cd engine && cargo build --release --locked -p vaakya-server -p vaakya-mcp

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ffmpeg ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/engine/target/release/vaakya-server /src/engine/target/release/vaakya-mcp /usr/local/bin/
COPY fonts/ /app/fonts/
COPY models/ggml-large-v3-turbo-q5_0.bin models/ggml-small-q5_1.bin /app/models/
COPY models/indicconformer-600m/ /app/models/indicconformer-600m/
COPY models/onnxruntime/lib/ /app/models/onnxruntime/lib/
ENV VAAKYA_BIND=0.0.0.0:8080 VAAKYA_DATA_DIR=/data VAAKYA_MEDIA_ROOT=/data/media \
    VAAKYA_MODEL=/app/models/ggml-large-v3-turbo-q5_0.bin VAAKYA_INDIC_MODEL_DIR=/app/models/indicconformer-600m \
    ORT_DYLIB_PATH=/app/models/onnxruntime/lib/libonnxruntime.so VAAKYA_FONTS_DIR=/app/fonts \
    VAAKYA_REQUIRE_SIGNED=1
EXPOSE 8080
CMD ["vaakya-server"]
```
The bundled `libonnxruntime.so` is the **aarch64** build; on x86_64 hosts download the matching ONNX Runtime
1.32.0 release instead. Which whisper model to bake in is a routing decision (see `reports/ASR_INDIC_SUMMARY.md`).

```sh
docker build -t vaakya-engine -f engine.Dockerfile .
docker run -d --name vaakya-engine -p 8080:8080 -v vaakya-data:/data \
  -e VAAKYA_ENGINE_TOKEN="$VAAKYA_ENGINE_TOKEN" vaakya-engine
curl -s http://localhost:8080/health      # {"ok":true,"product":"Vaakya",...}
```
Then set the Worker's `VAAKYA_ENGINE_URL` to the engine's HTTPS origin and the same `VAAKYA_ENGINE_TOKEN` secret.
Engine env vars: see the ENGINE block of `deploy/.env.example`.

### MCP server
`vaakya-mcp` calls the **App** API (`VAAKYA_API_URL`) with the user's personal API key; it never talks to the
engine. Two ways to offer it (details in `docs/MCP.md`):
- **stdio** — users run the binary locally (Claude Desktop/Code) with `VAAKYA_API_URL` + `VAAKYA_API_KEY`.
- **HTTP** — host `vaakya-mcp http --bind 0.0.0.0:8788` next to the engine (or its own small container) behind
  TLS at e.g. `https://mcp.<domain>/mcp`; clients send their own key. Set `VAAKYA_MCP_ALLOWED_ORIGINS`, keep
  `VAAKYA_MCP_ALLOW_PRIVATE_URLS=0`. Note its default bind `127.0.0.1:8787` is the same as the engine's default —
  pick a different port when co-hosting.

## Deploy order (first time)
1. Engine host up, `/health` OK, token set, reachable over HTTPS.
2. `pnpm install`; copy `wrangler.toml`; fill `[vars]`.
3. D1: `migrate:create` → `migrate` (remote) → seed.
4. Secrets (`wrangler secret put …`).
5. `opennextjs-cloudflare build` → `preview` → `deploy`.
6. Add the production hostname to Turnstile; configure Razorpay webhook URL `https://<origin>/api/webhooks/razorpay`.
7. Smoke checks above. 8. Enable R2 and repeat 5 (uploads/media only work after this and gap #2 is fixed).
