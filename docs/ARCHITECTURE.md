# Vaakya — Architecture (Stage A)

Working name **Vaakya** is a single constant in each half: `engine/crates/vaakya-core/src/config.rs::PRODUCT_NAME`
and `web/src/lib/product.ts::PRODUCT_NAME` (env `PRODUCT_NAME` overrides the web side).

> Stack decision (user, 2026-12-23): **all processing in Rust**; **Payload CMS 3.x (Next.js/TypeScript,
> Postgres)** only for accounts, plans/billing, admin and content. The original FastAPI/Python plan was dropped
> before any Python engine code existed. Python remains only for offline test-data and measurement scripts in
> `scripts/` (never shipped).

```
            ┌──────────────── Browser / Tauri desktop (Stage B/C) ─────────────────┐
            │ editor UI · preview · client-side render (WebCodecs/wasm, default)    │
            └───────────────┬───────────────────────────────────────┬──────────────┘
                            │ HTTPS (session cookie / JWT)          │ (direct upload, Stage B)
            ┌───────────────▼────────────────┐   HTTP + Bearer    ┌─▼──────────────────────────────┐
            │ Payload 3 app (web/)           │ ─────────────────▶ │ vaakya-server (axum, Rust)     │
            │ users · plans · subscriptions  │   /v1/media        │ job queue (crash-safe)         │
            │ credit-ledger · projects ·     │   /v1/jobs         │ pipeline: decode→VAD→ASR→      │
            │ media · payments · admin UI    │   /v1/romanize …   │ script-guard→translit→segment→ │
            │ webhooks (Razorpay/Stripe)     │ ◀───────────────── │ trim→export · usage ledger     │
            └───────────────┬────────────────┘   job JSON + usage └──┬─────────────────────────────┘
                            │ Postgres                              │ ffmpeg CLI · whisper.cpp (ggml)
                        [Postgres]                              [local disk / R2 temp objects]
```

## 1. Rust engine — Cargo workspace `engine/`
| crate | role |
|---|---|
| `vaakya-core` | pure processing library, no network: `audio` (ffmpeg-CLI decode → 16 kHz mono f32, WAV I/O, ffprobe), `vad` (adaptive-floor energy VAD), `translit` (Brahmic + Perso-Arabic → Roman; ISO & colloquial; script detect/convert; gold-set evaluator), `segment` (cue builder + line breaker), `trim` (Auto Trim planner, reversible cuts, retiming, ffmpeg filter & render), `export` (SRT, WebVTT w/ word timestamps, ASS w/ `\k` karaoke, JSON), `metering` (billed-seconds rule, quota check, idempotent fsync'd JSONL ledger) |
| `vaakya-asr` | `Asr` trait; `WhisperAsr` (whisper-rs 0.16 → whisper.cpp, ggml models, CPU by default; word timestamps via `token_timestamps + max_len=1 + split_on_word`); `FakeAsr` for tests; `KeyGated` placeholder for hosted providers |
| `vaakya-cli` | `vaakya transcribe|trim|romanize|eval-translit|vad` for local use and measurement |
| `vaakya-server` | axum HTTP API, job store, worker, pipeline, auth |

### 1.1 Job queue & crash safety
- Each job is one JSON file `data_dir/jobs/<uuid>.json`, written **temp file → fsync → rename** on every state
  change (queued → running → done/failed). A crash never leaves a half-written record; torn temp files are ignored.
- On start the server reloads all jobs; `queued`/`running` ones are re-queued (`attempts` increments). Tested
  (`crash_recovery_requeues_running_jobs`).
- Idempotency: `idempotency_key` on `POST /v1/jobs` returns the existing job (Payload uses `project:<id>:<updatedAt>`).
- Workers: one tokio task feeding `spawn_blocking` (ASR is CPU-bound). Scale-out = more engine instances behind a
  queue (Stage C: Postgres `SKIP LOCKED` or Redis stream; the job record format already carries everything).

### 1.2 API (all `/v1/*` require `Authorization: Bearer $VAAKYA_ENGINE_TOKEN`, constant-time compare)
| method | path | purpose |
|---|---|---|
| GET | `/health` | public liveness, product name, loaded model, Roman languages |
| POST | `/v1/media` | raw upload (`x-filename` header) → `media_path` under media root |
| POST | `/v1/jobs` | `{account, media_path, language?, script: native|roman|both, roman, segment, trim?, quota, idempotency_key?}` → 202 `{id}` |
| GET | `/v1/jobs/{id}` | status, result (transcript, words, cues native/roman, SRT/VTT/ASS, trim plan, usage, timings, warnings) |
| POST | `/v1/romanize` `/v1/segment` `/v1/export` `/v1/trim/plan` `/v1/trim/toggle` | stateless editor helpers (re-segment, restore a cut, re-export) |
| GET | `/v1/usage?account=` | metering ledger |
Paths are canonicalised and must stay inside the media root (traversal test).

### 1.3 ASR provider abstraction
- **Default & only enabled:** local whisper.cpp. Models: ggml `tiny`/`base` for tests (CPU), `large-v3-turbo-q5_0`
  for production quality (CPU or GPU build of whisper.cpp; CUDA/Metal/Vulkan are build features of whisper-rs).
- **Hosted adapters (designed, not implemented, never called in Stage A):** Groq Whisper, Deepgram, AssemblyAI,
  OpenAI, Sarvam (Indic). Each implements `Asr`; enabled only when its key exists in the server's secret store;
  selection per job (`provider` field) with fallback order configured by ops. Key-less build returns
  `AsrError::Disabled` (`KeyGated`).
- **Script guard (beyond competitor parity):** when a forced Indic language comes back in the wrong script
  (Whisper sometimes answers Hindi in Latin/Urdu, Kannada in CJK), retry once with a native-script prompt; if
  still wrong, emit a warning instead of silently shipping garbage.
- **Word timestamps:** whisper.cpp token timestamps with one-word segments. Planned refinement: whisper.cpp DTW
  alignment heads (`DtwParameters`, exposed by whisper-rs) for tighter word onsets; measured onset error is in
  `reports/ASR_QUALITY.md`.

### 1.4 Indic transliteration (`vaakya-core::translit`)
- Native → Roman for **15 languages**: hi, mr, ne, sa (Devanagari), bn, as (Bengali-Assamese), pa (Gurmukhi),
  gu, or, ta, te, kn, ml, ur and sd (Perso-Arabic). Native-script output is the ASR text itself;
  `convert_script` maps between Brahmic blocks (e.g. Devanagari → Gurmukhi).
- Brahmic parser works on Unicode block **offsets** (all nine blocks share the ISCII layout), building syllables
  (onset cluster + vowel + nasal/visarga); tables written by hand from the Unicode charts — **no third-party data
  table bundled**. (Aksharamukha [AGPL] / indic-transliteration [MIT] were considered; the latter is used only
  offline to cross-check our ISO layer.)
- Two renderers: `Iso` (ISO-15919-like with diacritics, for verification) and `Colloquial` (ASCII "-ish" text).
- **Colloquial normaliser** (per-language `LangRules`): final + medial schwa deletion (Hindi-belt, Bengali), Bengali
  inherent `o`, long-vowel doubling only in the first syllable when closed/initial (`kaam`, `aap` but `jata`,
  `pata`; Dravidian: first syllable `naanu`), geminate & aspirated-geminate collapsing (`accha`, `patthar`),
  nasal → n/m by place, ज्ञ → gy, cluster व → w (`swagat`), Tamil voicing (`enga`, `adhu`, `romba`), Malayalam
  final-virama `u` and `ṟ` → t (`ente`, `patti`), Bengali `য` → j, Punjabi addak ignored, Gujarati silent final
  nasal; plus a small common-word lexicon (नहीं→nahi, में→mein, …). User option `long_vowels: auto|single|double`.
- Urdu/Sindhi: abjad heuristics + lexicon (lower accuracy; reported separately).
- Cost: microseconds of CPU — no LLM call needed (the competitor's privacy page says it sends transcripts to an LLM
  for this). Optional **LLM polish adapter** (key-gated, off by default) for names/English loanwords.

### 1.5 Translation adapter
- Whisper `translate=true` gives X→English for free (exposed via `AsrOptions.translate`).
- Other target languages: adapter trait, offline candidate = Argos/CTranslate2 models run from Rust via
  `ct2rs` (Stage B evaluation), else key-gated hosted LLM/Sarvam. NOT implemented in Stage A.

### 1.6 Caption layout & line-breaking (`segment`)
Max chars/line (42), max lines (2), max CPS (17), min/max duration (0.8 s / 6 s), pause break (0.6 s), sentence-end
break, optional `max_words` (1–6 word "short-form" mode), balanced two-line split with orphan penalty and
punctuation preference, anti-orphan cue rebalancing, CPS/min-duration extension without overlapping the next cue.
Planned (Stage B): "fill gaps", per-cue delay, manual split/merge — all stateless re-segment calls.

### 1.7 Style engine (Stage B — not built)
Rust renderer, two outputs from one style spec (JSON): (a) ASS for ffmpeg/libass burn-in; (b) a wasm build of the
same layout code for live browser preview, so preview == export. Per-word styling, active-word highlight, pill,
stroke, shadow, glow, blend modes, safe-zone aware placement, auto-fit. **All style designs and names will be
original** (see CLEANROOM.md).

### 1.8 Auto Trim (`trim`)
Inputs: word timings + VAD silences. Detectors (each produces a `Cut {id, start, end, reason, words, detail,
confidence, active}`): repeated takes / false starts (n-gram 2–8, token-Levenshtein ≥ 0.8, keep the later take),
stutters (repeated short word, partial word / hyphen), fillers (hard list always; soft list incl. Indic
"matlab/yaani/ante/mane/mhanje/etle/andre/pinne" only when isolated by pauses or in aggressive mode;
native-script fillers matched after romanisation), silences (gap > 0.5 s, 0.12 s padding, intersected with VAD).
Reduplication ("dheere dheere") is proposed, not applied. Nothing is destructive: `restore(id)`/`apply(id)`,
`keep_segments()`, `map_time()`, `retime_words()` (captions follow the cut), `ffmpeg_filter()`, `render()`.

### 1.9 Export
SRT, WebVTT (inline word timestamps), ASS (karaoke `\k`), JSON (cues + words). Video export: ffmpeg CLI
(burn-in via ASS, trims via filter graph); 720p watermark/1080p/4K limits enforced from plan entitlements passed in
the job request (Stage B).

### 1.10 Metering
The engine measures; Payload owns money. Rule: billed seconds = ceil(audio seconds), min 1 (mirrors hosted ASR
billing). Meters: `caption_seconds`, `trim_seconds`, `translit_seconds`. The job request carries the user's
remaining balances; the engine refuses (`insufficient_quota`) before ASR if the audio is longer. Every job writes
one usage record per meter to an fsync'd JSONL ledger keyed `(job_id, meter)`; Payload debits its own ledger with
idempotency key `usage:<job>:<meter>`, so retries/re-syncs never double-charge (tested on both sides).

## 2. Payload app — `web/` (Payload 3.97, Next.js 16, TypeScript)
| collection | purpose |
|---|---|
| `users` | auth (email+password now; email-OTP/Google later), role, current plan, expiry |
| `plans` | sellable plans (GST-incl. paise / USD cents), allowances, entitlements (resolution, fps, watermark, fonts, devices) |
| `subscriptions` | user↔plan periods, provider + ref |
| `credit-ledger` | append-only grants (+) and usage (−) per meter; unique `idempotencyKey`; balance = Σ |
| `projects` | owner, media, language, script, aspect, background, auto-trim flag, engine job id, transcript/captions/trim plan JSON, SRT, status |
| `media` | uploads (video/audio), owner |
| `payments` | every verified webhook once (unique `eventKey`), raw payload, applied/ignored |
Access: users see only their own projects/media/ledger/payments/subscriptions; admins see all (admin panel at `/admin`).
DB: `postgresAdapter` when `DATABASE_URL` starts with `postgres`, else `sqliteAdapter` (local dev file).

Service layer `web/src/lib/`: `engine.ts` (HTTP client), `transcribe.ts` (`startTranscription` checks balances,
uploads media to the engine, creates the job with quota + idempotency key; `syncProject` pulls results and debits
usage once), `credits.ts`, `payments.ts`, `endpoints.ts` (`POST /api/engine/projects/:id/transcribe|sync`,
`GET /api/me/balance`, `POST /api/checkout/test-order`, `POST /api/webhooks/razorpay|stripe`).

### 2.1 Payments (test-mode stubs only)
- Razorpay: verify `X-Razorpay-Signature = HMAC_SHA256(webhook_secret, raw_body)`; on `payment.captured` with
  `notes.user_id/plan_slug` and **amount == plan price** → subscription + grants. Stripe: `Stripe-Signature`
  `t=…,v1=…` over `t.raw_body`, 5-minute tolerance; `checkout.session.completed`.
- Replays are no-ops (unique `eventKey`); amount mismatches are recorded as `ignored`.
- No outbound calls; `createTestOrder` returns fake `order_test_…`/`cs_test_…` ids. Real order creation
  (Razorpay Orders/Subscriptions, Stripe Checkout) is a Stage C task behind keys.

### 2.2 Minutes, not credits (user requirement 2026-12-23)
User-facing: every plan has **one minute allowance** shared by captions and Auto Trim; UI says "minutes" only.
Internal: engine meters `caption_seconds`/`trim_seconds`; Payload's append-only ledger (renamed `usage-ledger`
in Stage B) debits one `minutes` balance with idempotent keys; `plans.captionMinutes/trimMinutes` collapse to
`plans.minutes`. Trim of already-captioned footage reuses the transcript and is not charged twice (same job id).
Router rule: paid ASR API fallback ≤ 10% of a plan period's minutes (keeps worst-case margin positive — COST_AND_PRICING.md §5).

### 2.3 Sessions, devices, free trial (plan)
- Free plan = trial: 10 min/month, 1080p, no watermark, SRT. Multi-device allowed (Free 2, paid 3–6 concurrent
  sessions); sessions listed in Account with "sign out" — no blocking modal, no removal quota.
- Abuse protection without a harsh lock: one free allowance per verified account (email OTP / Google / Apple
  sign-in), Cloudflare Turnstile on sign-up and on free-minute grants, device-fingerprint-lite (hashed install id +
  coarse UA/platform, stored hashed, purpose-limited) to rate-limit repeat free accounts; disposable-email list.
- Usage meter always visible ("42 of 150 minutes left · resets 1 Jan"); jobs show minutes before they start.

### 2.4 "Get to know you" onboarding profile (Stage B builds; planned here)
Payload collection `user-profiles` (1:1 with `users`, owner-only read, admin read via role): `ageBand`
(under-13 blocked / 13–17 / 18–24 / 25–34 / 35–44 / 45+ / prefer-not), `gender` (woman/man/non-binary/self-describe/
prefer-not), `role` (creator/influencer, editor, agency, educator, business, student, other), `makes` (multi:
reels/shorts, YouTube long-form, podcasts, courses, ads, other), `languages` (multi, from our 15 + English),
`heardFrom`, `followerRange` (optional), `consentVersion`, `consentedAt`, `purposes` (personalisation, aggregate
analytics), `deletedAt`. All fields optional; skip on every screen; 4–5 tappable-card screens with progress dots.
Compliance: explicit consent text naming purposes (DPDP Act 2023 notice + consent; GDPR Art. 6/7), purpose
limitation (personalise defaults + aggregate analytics only), no sale/sharing, export + delete on request (deletes
profile row and analytics contributions), retention until account deletion. Under-18: users declaring 13–17 get
no profiling/targeting and the flow asks for parent/guardian confirmation per DPDP s.9 (verifiable parental
consent) before optional fields are stored; under-13 cannot create an account.
Admin: a Payload admin view (custom dashboard component) with counts by age band, role, language, source and
free→paid conversion, aggregated with a minimum cell size (k ≥ 10) so no individual is identifiable.
Personalisation: default caption language/script and style suggestions from `languages`/`makes`.

## 3. Ship targets: web, iOS, Android, desktop (plan — user requirement 2026-12-23)
**One Rust engine, four shells.** Tauri 2 (stable for desktop + iOS + Android since 2 Oct 2024) wraps the same
web UI; the engine crates link in-process on device (no HTTP), and the cloud engine is used when the device can't.
| target | shell | on-device ASR | billing |
|---|---|---|---|
| Web | Next.js app (Payload front-end) on Cloudflare Workers | none (browser → cloud engine); render in browser (WebCodecs/wasm) | Razorpay (INR), Stripe (USD) |
| Android (Play + direct APK) | Tauri 2 Android | whisper.cpp via vaakya-asr (NEON) for English/drafts; Indic → cloud | Play Billing (15%; India user-choice billing −4 pts); APK build → Razorpay |
| iOS (App Store) | Tauri 2 iOS | whisper.cpp with Metal (Core ML encoder optional) | Apple IAP (15% SBP / 30%) — required for in-app digital purchases (3.1.1); web purchases usable in-app only if also sold as IAP (3.1.3(b)) |
| macOS/Windows/Linux | Tauri 2 desktop | whisper.cpp Metal/Vulkan/CUDA, IndicConformer via ONNX Runtime | web checkout |
Entitlements live in Payload: store receipts (App Store Server API / Play Developer API notifications) and
Razorpay webhooks all land on the same `subscriptions` + usage ledger, so a user's minutes are the same everywhere.

**On-device ASR evaluation (Stage A evidence; phones NOT TESTED):**
- Our aarch64 2-vCPU measurements (ASR_QUALITY.md §3): tiny 21×, base 10.5×, small 2.5×, turbo 0.42× real time
  on long-form audio — a modern phone's big cores + Metal/NEON are faster than this box.
- Published phone results (not verified by us): iPhone 13 Pro Max (A15) with Metal — small.en full run 1.9 s, Core ML
  encoder 0.96 s (whisper.cpp PR #1270, https://github.com/ggml-org/whisper.cpp/pull/1270); iPhone 17 Pro Max
  (A19 Pro) large-v3-turbo q5_0 via Metal: 16.8 s audio in 1.15 s (https://github.com/carloshpdoc/WhisperMetalKit);
  turbo crashed on an iPhone 12 mini GPU (whisper.cpp issue #2470); Android whisper.cpp speed varies widely by SoC.
- **Quality decides it:** tiny/base/small are unusable for Indic on our data (wrong script, WER ≈ 1.0), and the
  better Indic model (IndicConformer-600M) is too large for low-end phones. ⇒ **Default: server ASR for Indic
  languages on all phones**; on-device whisper (base/small) for English, offline drafts and privacy mode; turbo
  on-device only on recent iPhones (A17+/8 GB) behind a capability check. On-device minutes still count against the
  allowance (fair across platforms) but cost us ~₹0.
- Rendering: on device by default (phones and browser), server render only as fallback — keeps cost per minute low.

## 4. Plugins plan (Stage C)
- Premiere Pro / After Effects: UXP/CEP panel calling the desktop app or cloud engine; import SRT/word-JSON as
  caption track (PR) or editable text layers (AE) honouring sequence in/out and speed — via our JSON export.
- DaVinci Resolve (free & Studio): Python/Lua script that imports our SRT/ASS into the media pool.
- One account, shared balance; plugins do not consume a device seat.

## 5. Security & privacy
Bearer token between Payload and engine (rotate via env), path confinement, upload size limit, media deleted after
processing (Stage B retention job; 24 h backstop), no training on user content, no third-party AI calls by default
(all ASR/translit local). Secrets only via env/secret store; none in repo.

## 6. Hosting without egress (plan — user requirement 2026-12-23)
FluxoCut's sign-in consent showed a supabase.co domain (user observation); we avoid metered egress instead:
- **Cloudflare R2** for uploads/exports/fonts/models (egress free), lifecycle rule deletes media after 24 h (7 days max if pinned).
- **Cloudflare Workers** (Payload via OpenNext, Workers Paid for admin CPU) + static assets; **Turnstile** on sign-up;
  **Cloudflare Access** in front of `/admin` and the engine's admin endpoints.
- **Postgres**: Neon (or any managed Postgres) through **Hyperdrive**; D1 is the fallback adapter (Payload has an official D1 template).
- **Engine/GPU** off Cloudflare: GPU pod (RunPod-class) or rented GPU box running `vaakya-server`; pulls media from R2 by
  presigned URL, posts results to Payload. A CPU worker (e.g. Oracle Always Free A1, 2 OCPU/12 GB) serves dev/free load.
- Costs and citations: COST_AND_PRICING.md §6. Feasibility notes: R2 adapter is beta; Workers can't run `sharp`;
  Payload+Postgres on Workers needs pooling disabled (Hyperdrive solves latency). NOT TESTED in Stage A.

## 7. ASR engine roadmap
Primary for Indic: AI4Bharat IndicConformer-600M (MIT) via ONNX Runtime from Rust (`ort`), GPU; whisper large-v3-turbo
(MIT) for English/other languages; Rust transliteration for Roman/Hinglish; Sarvam Saaras v4 (`codemix`/`translit`)
as capped paid fallback. Evidence and ranking: reports/ASR_QUALITY.md §6. Not yet integrated (Stage B).

## 8. Free / open resources we can use (licence notes)
| resource | licence | note |
|---|---|---|
| whisper.cpp / ggml | MIT | engine core (via whisper-rs, Unlicense) |
| OpenAI Whisper weights (tiny…large-v3-turbo) | MIT | ggml conversions from HF ggerganov/whisper.cpp |
| AI4Bharat IndicConformer-600M, IndicWhisper (Vistaar) | MIT | HF model is gated (accept terms); verify attribution text |
| Meta Omnilingual ASR (omniASR) | Apache-2.0 (models/code); corpus CC-BY-4.0 | candidate for long-tail languages |
| Meta MMS | CC-BY-NC-4.0 | **not for commercial use** — excluded |
| NVIDIA Canary-1B-v2 / Parakeet-TDT-0.6B-v3 | CC-BY-4.0 | no Indic → not used |
| AI4Bharat IndicTrans2 (translation) | MIT | candidate for caption translation (Stage C), verify per-checkpoint licence |
| FFmpeg | LGPL-2.1+ (GPL if built with x264/x265) | ship an LGPL build (OpenH264 or platform encoders: VideoToolbox/MediaCodec/WebCodecs) in apps; server may use GPL build as a separate process |
| Google Fonts | mostly SIL OFL 1.1 (some Apache-2.0) | 221 candidates verified: reports/FONTS_AND_STYLES_PLAN.md |
| Noto (incl. all Indic scripts, Nastaliq Urdu) | SIL OFL 1.1 | fallback for every script |
| Tauri 2 | MIT / Apache-2.0 | desktop + mobile shells |
| Payload CMS | MIT | accounts/billing/admin |
| PostgreSQL | PostgreSQL licence | |
| axum / tokio / serde / hound | MIT / Apache-2.0 | |
| ONNX Runtime (`ort` crate) | MIT / Apache-2.0 | for IndicConformer |
| espeak-ng | GPL-3.0 | offline test data only, **not shipped** |
| Free tiers | Cloudflare R2 (10 GB-mo, 1M A / 10M B ops), Workers Free (100k req/day; admin needs Paid $5), Oracle Always Free A1 (2 OCPU/12 GB), Neon free tier (verify limits at signup) | dev/staging; production on paid tiers |
