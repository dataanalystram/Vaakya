# Cost & pricing — Vaakya (rev. 2026-12-23 23:45 GMT: storage, multi-track render, BYOK — R12/R14)

Generated artefacts (all from one script, so they always agree):
`scripts/build_unit_economics.py 0.42 2.54 10.54` →
`reports/unit_economics.xlsx` (live formulas: Inputs → CostPerMinute → Plans → StorageScenarios → BreakEven),
`reports/unit_economics.csv` (same model evaluated in Python, one row per plan × channel),
`reports/data/unit_economics_cost_per_min.csv`, and **`deploy/plan_limits.json`** (machine-readable limits for
Payload seed, engine quota checks and apps). Every input is a cited official page, MEASURED on our box, or
highlighted ESTIMATE/POLICY in the Inputs sheet. Sources: `research/SOURCES_COST.md`, `research/BYOK_PROVIDERS.md`.
₹ at 92.79/USD. The xlsx formulas mirror the Python model column-for-column; they were **not** re-calculated in a
spreadsheet engine here (no LibreOffice on the box) — open in Excel/Sheets to recalc.

> What changed vs the 04:02 version: per-minute 7-day media storage was replaced by **per-plan storage quotas**
> (full quota held all month + post-lapse grace, worst case); server render is now a **measured multi-track 1080p
> composite** and capped per plan ("cloud export"); 4K/60 render on device; **BYOK/local models** added (R14);
> IndicConformer CPU speed (measured) added; app prices for Pro/Studio raised to keep the Apple-30% channel ≥10%.

## 1. User-facing model (unchanged principles)
- Plain plans; **one minute pool** per period for captions + Auto Trim + cloud export (one minute of footage = one
  minute). No "credits"/"tokens" anywhere. Top-ups add pool minutes that never expire.
- **Storage** is a separate, plain quota in GB with a stated retention rule (not a currency).
- **Device export is unlimited** on every plan (browser WebCodecs / Tauri native encoders render on the user's
  hardware, up to the plan's resolution/fps). **Cloud export** (server render for weak devices / background jobs) is
  capped per plan at 1080p30 — 4K and 60 fps always render on device. FluxoCut also renders in the browser, so
  this is parity plus an extra.
- **BYOK / local models (R14):** a job that runs on the user's own API key (Groq, Gemini, Deepgram, ElevenLabs,
  AssemblyAI, Sarvam, OpenAI) or a local model (built-in whisper.cpp, Ollama) **does not use pool minutes**. We still
  meter storage and cloud export, and apply a fair-use BYOK cap (anti-abuse; it bounds our platform + alignment cost).
  Server-side word alignment runs only when the provider returns no word times (Ollama, some APIs), with its own cap;
  beyond it, alignment runs on device.

## 2. Cost per unit (₹, `reports/data/unit_economics_cost_per_min.csv`)
| component | ₹ | basis |
|---|---|---|
| ASR GPU self-host A5000 avg / worst util (30% / 10%) | 0.028 / 0.084 per min | RunPod $0.27/h; ~50× RT ESTIMATE (no GPU here) |
| **ASR CPU IndicConformer RNNT, 2 vCPU at 10% util** | **0.080 per min** | **RTF 10.5× MEASURED** (CTC 20.25×) — the Indic path no longer needs a GPU to hit the worst-case budget |
| ASR CPU whisper turbo q5_0 (2 vCPU, 50% util) | 0.399 per min | RTF 0.42× MEASURED (English/other languages) |
| Sarvam STT (fallback, ≤10% of pool) | 0.49 per min | https://www.sarvam.ai/api-pricing |
| LLM Roman polish (optional) | 0.024 per min | token ESTIMATE × gpt-6-luna list |
| Transient ASR audio in R2 (1 day, 2 Class A) | 0.0009 per min | only 16 kHz mono audio is uploaded (1.92 MB/min) |
| **Pool minute — average / WORST** | **0.036 / 0.149** | worst = GPU 10% util + 10% Sarvam + 100% polish + transient |
| Pool minute — CPU-only whisper turbo / stress (100% Deepgram) | 0.407 / 0.563 | not policy cases |
| **Cloud export 1080p30 multi-track (CPU)** | **0.625 per min** | **MEASURED 0.268× RT** (2 video lanes + PiP + colour + caption box/text + music ducking + AAC, x264 veryfast) on 2 vCPU **under load avg 9.95** → pessimistic; ÷50% util |
| Cloud export 4K (stress only) | 2.50 per min | ×4 pixel ESTIMATE; 4K bench was OOM-killed on the shared box → 4K stays on device |
| **Storage, worst, per GB-month** | **1.89** | R2 Standard $0.0185 + 18 Class A/GB (64 MiB parts) + 5,000 Class B/GB-month (ESTIMATE); **egress ₹0** |
| BYOK minute — platform only / with server alignment | 0.002 / 0.041 | ESTIMATE / CTC-pass ESTIMATE at 10% util |
| Platform (Workers req + CPU + D1) per paying user-month, worst | 4.64 | ESTIMATE: 100k requests + 1M CPU-ms |
| GPU NVENC reference (not used in base case) | — | Ampere NVENC P5 1080p H.264 266 fps (NVIDIA App Note 13.1) |

Cloudflare facts used (official pages fetched today): R2 Standard **$0.015 → $0.0185/GB-mo** (new subscriptions from
1 Jan 2027; existing PAYG subs move on 15 Mar 2027 — R2 is not yet enabled on our account, so the model uses
$0.0185 throughout); IA $0.01 with 30-day minimum and **$0.01/GB retrieval** (so IA is *not* used for user media —
downloads would cost us); Class A $4.50/M, Class B $0.36/M, deletes/aborts free; **egress free**; object ≤4.995 TiB,
≤10,000 parts, default lifecycle aborts incomplete multipart uploads after 7 days. Workers: **request body 100 MB on
Free/Pro zones** → uploads must go browser → R2 via presigned multipart, never through a Worker; 30 s CPU default
(5 min max); static assets ≤25 MiB/file. D1: **10 GB max per database (fixed)**, 2 MB row, 50 MB result, 25B reads +
50M writes + 5 GB included → projects/captions JSON fits easily, but the ledger/analytics must be sharded or kept in
Neon Postgres once a single DB nears 10 GB. Pages/static: fonts and the music library ship as static assets (free requests).

## 3. Channels and fees (unchanged)
Web Razorpay 2% (+18% GST on fee) +0.9% recurring card mandates · Google Play 15% · Apple 15% SBP / 30% standard
(modelled on tax-exclusive price). App prices are higher than web only to absorb store fees; web is always cheapest.
Apple 3.1.1/3.1.3(b): in-app digital goods via IAP; web-bought plans usable in app if also sold as IAP.

## 4. Plans (₹ GST-incl.; full limits in `deploy/plan_limits.json`)
| plan | web | app | pool min | storage | retention | cloud export | BYOK fair-use (server-align) | max upload | export | devices | MCP |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Free | 0 | 0 | 10/mo | 1 GB | media deleted 3 days after upload; project data 180 days | device only | 600 (20) | 2 GB | 1080p30, no watermark, MP4 + SRT/VTT/TXT | 2 | read |
| Starter (7 d, once) | **15** | 29 | 20 | 2 GB | pass + 7 days | device only | 300 (10) | 4 GB | 1080p30, + MOV/WebM, ASS, audio-only | 2 | full |
| Week Pass | 59 | 79 | 45 | 10 GB | pass + 7 days | 20 min | 1,200 (60) | 4 GB | 1080p60 | 3 | full |
| Creator /mo | 249 | 299 | 150 | 25 GB | while subscribed; 7-day download-only grace | 60 min | 3,000 (120) | 10 GB | 1080p60 | 3 | full |
| Pro /mo | 449 | 599 | 420 | 50 GB | same | 90 min | 6,000 (240) | 25 GB | **4K60 on device**, HEVC, captions-only alpha (ProRes 4444 / VP9 alpha) | 5 | full |
| Studio /mo | 899 | 1,199 | 1,200 | 100 GB | same | 120 min | 10,000 (480) | 50 GB | 4K60 on device, all formats, custom bitrate | 8 | full |
| Yearly | 10× monthly (web 2,490 / 4,490 / 8,990; app 2,990 / 5,990 / 11,990) | | | | | | | | | | |
| Top-up | 49 | 69 | +120 (never expire) | — | — | — | — | — | — | — | — |
| **Storage add-on** | **349** | 449 | — | **+100 GB/mo** (stack ≤4) | on lapse: excess media download-only 7 days, then oldest-first deletion after 3 warnings | — | — | — | — | — | — |

vs FluxoCut (https://fluxocut.com/pricing, re-read today): every web price ≤ theirs for the comparable tier
(₹15 vs ₹15, ₹59 vs ₹69, ₹249 vs ₹299, ₹449 vs ₹469, ₹899 vs ₹969); ₹/min web 0.75 / 1.31 / 1.66 / 1.07 / 0.75 vs
their 5.00 / 4.60 / 3.32 / 1.95 / 1.62 (caption minutes only); FluxoCut stores projects **only in the browser** (0 GB
cloud), Free = 2 min lifetime 720p watermarked, devices 1/1/2/3/5 vs ours 2/2/3/3/5/8. **App** prices for Pro/Studio
(₹599/₹1,199) are above FluxoCut's web prices; FluxoCut sells only on the web, so the like-for-like comparison is web.

## 5. Worst-case margins per plan and channel (`reports/unit_economics.csv`)
Worst case = 100% of pool minutes at the worst pool minute + full cloud-export cap + **storage quota full all month
plus post-lapse grace** (subs: 7 days; passes: 7 days after the pass) + full BYOK server-alignment cap + full BYOK
fair-use platform cost + platform worst. Net revenue = price/1.18 − channel fee − support.
| plan | channel | price ₹ | net rev ₹ | pool | cloud export | storage | BYOK | platform | **COGS worst ₹** | **margin worst** | margin avg |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Starter | web | 15 | 9.36 | 2.98 | 0 | 1.77 | 0.97 | 1.08 | 6.80 | **27%** | 87% |
| Starter | Play / Apple 15% | 29 | 17.89 | | | | | | 6.80 | **62%** | 93% |
| Starter | Apple 30% | 29 | 14.20 | | | | | | 6.80 | **52%** | 91% |
| Week Pass | web | 59 | 45.61 | 6.72 | 12.50 | 8.83 | 4.71 | 1.08 | 33.84 | **26%** | 83% |
| Week Pass | Play / Apple 15% | 79 | 53.91 | | | | | | 33.84 | **37%** | 86% |
| Week Pass | Apple 30% | 79 | 43.86 | | | | | | 33.84 | **23%** | 82% |
| Creator /mo | web | 249 | 192.50 | 22.38 | 37.51 | 58.31 | 10.53 | 4.64 | 133.38 | **31%** | 83% |
| Creator /mo | Play / Apple 15% | 299 | 205.38 | | | | | | 133.38 | **35%** | 84% |
| Creator /mo | Apple 30% | 299 | 167.37 | | | | | | 133.38 | **20%** | 80% |
| Pro /mo | web | 449 | 355.14 | 62.68 | 56.27 | 116.62 | 21.06 | 4.64 | 261.27 | **26%** | 83% |
| Pro /mo | Play / Apple 15% | 599 | 421.48 | | | | | | 261.27 | **38%** | 85% |
| Pro /mo | Apple 30% | 599 | 345.34 | | | | | | 261.27 | **24%** | 82% |
| Studio /mo | web | 899 | 721.10 | 179.08 | 75.03 | 233.24 | 38.42 | 4.64 | 530.40 | **26%** | 84% |
| Studio /mo | Play / Apple 15% | 1,199 | 853.69 | | | | | | 530.40 | **38%** | 87% |
| Studio /mo | Apple 30% | 1,199 | 701.27 | | | | | | 530.40 | **24%** | 84% |
| Creator /yr (per mo) | web / 15% / Apple 30% | 207.5 / 249.2 | 160.95 / 169.49 / 137.81 | | | | | | 123.27 | **23% / 27% / 10.6%** | 78–82% |
| Pro /yr (per mo) | web / 15% / Apple 30% | 374.2 / 499.2 | 298.26 / 349.57 / 286.12 | | | | | | 241.05 | **19% / 31% / 16%** | 81–84% |
| Studio /yr (per mo) | web / 15% / Apple 30% | 749.2 / 999.2 | 607.21 / 709.74 / 582.73 | | | | | | 489.95 | **19% / 31% / 16%** | 82–86% |
| Top-up +120 | web / 15% / Apple 30% | 49 / 69 / 69 | 37.37 / 46.70 / 37.93 | 17.91 | — | — | — | — | 17.91 | **52% / 62% / 53%** | 95–96% |
| Storage +100 GB | web / 15% / Apple 30% | 349 / 449 / 449 | 284.53 / 320.43 / 263.36 | — | — | 233.24 | — | — | 233.24 | **18% / 27% / 11%** | 73–78% |
| Free | web | 0 | −0.50 | 1.49 | 0 | 1.89 | 1.94 | 0.93 | 6.25 | acquisition cost ≤ ₹6.25/user/month | |

**Result: no plan × channel is negative at worst case; the lowest is Creator yearly on Apple-30% at 10.6%, then
Storage add-on on Apple-30% at 11.4%.** Free costs ≤ ₹6.25 per user-month at full use (acquisition).
Heavy-storage users (`StorageScenarios` sheet): 50 GB = Pro (26% web / 24% Apple-30); 100 GB = Studio (26% / 24%);
125 GB = Creator + 1 add-on ₹598 web (23% / 15%); 200 GB = Studio + 1 add-on ₹1,248 web (24% / 21%);
225 GB = Creator + 2 add-ons ₹947 web (21% / 14%).

What breaks it (guardrails, all written into plan_limits.json):
- **Cloud 4K export** or uncapped cloud export: 4K costs ₹2.50/min (estimate) plus 100% Deepgram pool (stress column) → Studio −79% to −47%, Pro −75% to −43%.
  ⇒ 4K/60 render on device only; cloud export capped at 1080p30.
- **CPU-only whisper turbo for every minute** (no GPU, no IndicConformer): Pro −7% to +12%, Studio −20% to +2% (negative on web and Apple-30%).
  ⇒ Indic minutes must run on IndicConformer (CPU measured 10–20× RT is enough) and English on GPU or whisper small.
- **Uncapped paid-API fallback** (100% Deepgram): Studio negative. ⇒ 10% API cap stays a hard rule.
- **Storage IA tier / long grace periods**: IA retrieval fees make downloads cost money; a 30-day Standard grace would
  cut Studio-on-Apple-30% to ~14%. ⇒ 7-day download-only grace, then delete (users warned 3 times by email + in app).
- **R2 price**: if CF prices rise again, storage is the most sensitive line (Studio storage = 44% of worst COGS).

## 6. Storage, uploads and edge cases (design decisions that keep the numbers true)
- Uploads: browser/app → **R2 presigned S3 multipart**, 64 MiB parts (≤10,000 parts ⇒ ≤640 GiB per object; larger
  parts for bigger files up to R2's 4.995 TiB), resumable via ListParts; our own lifecycle rule aborts incomplete
  multipart uploads after **1 day** (R2 default is 7). Quota is checked **before** CreateMultipartUpload (declared size)
  and again at Complete (actual size); overshoot → upload rejected, parts aborted (AbortMultipartUpload is free).
- **Captioning never needs the video upload**: the client extracts 16 kHz mono audio (1.92 MB/min) and uploads only
  that; video stays local unless the user turns on cloud sync / multi-device / cloud export. This is why Free can be
  1 GB without hurting the core feature.
- Quota exceeded: new uploads blocked with a plain message + "free up space / add storage"; editing and device export of
  existing projects keep working; local-only mode always available.
- Retention is enforced by R2 lifecycle rules per prefix (`free/` 3 days, `pass/` per-object expiry tag, lapsed subs
  moved to `grace/` 7 days) plus a nightly Worker cron that reconciles quotas (deletes are free operations).
- Long videos / VFR / HDR / rotation / unsupported codecs: probed on device (WebCodecs/ffprobe-wasm) before upload;
  VFR → CFR and HDR → SDR tone-map happen in the render step (device or cloud export) — cost included in the measured
  render minute only for SDR CFR input (HDR tone-mapping cost NOT measured).
- Project data (captions, edit decision list, styles) is KBs per project in D1/Postgres → not counted against quota.

## 7. BYOK policy (R14) — why every plan stays profitable
- BYOK minutes never touch the pool; the user's provider bills them. Our cost per BYOK minute is ₹0.002 when the
  provider (or the on-device model) returns word times, ₹0.041 when our server must align words.
- Fair-use caps (per period): Free 600, Starter 300, Week 1,200, Creator 3,000, Pro 6,000, Studio 10,000 BYOK minutes;
  server-alignment caps 20 / 10 / 60 / 120 / 240 / 480 min (beyond it, alignment runs on device). Worst-case BYOK cost
  is already inside §5 (e.g. Studio ₹38). Cloud export and storage limits apply exactly as for pool minutes.
- **Free + BYOK** is the generous combination the user asked for: 600 minutes/month on your own key or local model,
  unlimited device export, 1 GB cloud, worst cost to us ≈ ₹2/user-month for BYOK.
- Keys: stored in the device keychain by default (key never reaches our servers when the client calls the provider
  directly — Tauri apps; browsers where the provider allows CORS); optional server vault (AES-GCM, per-user data key)
  for cloud jobs. Free tiers that train on user data (Gemini Free) are labelled in the UI.
- Provider free tiers and prices for the UI/website: `research/BYOK_PROVIDERS.md`.

## 8. Hosting (fixed costs) and break-even
Lean fixed ≈ ₹25,000/month (part-time GPU pod or IndicConformer CPU boxes + one render box + Workers Paid $5 + Neon +
email; ESTIMATE). Contribution per paying user/month (web, average use, after subsidising 10 free users) = **₹186**
(was ₹232; storage and cloud export added). Break-even: **135 paying / ~1,485 total users** at ₹25k fixed; 538 at ₹1 lakh;
2,686 at ₹5 lakh.

## 9. NOT TESTED / estimates to replace with measurements
GPU throughput; render speed on an uncontended box and at 4K (bench OOM-killed); HDR tone-map and VFR→CFR cost;
real Class B reads per GB-month of an editor session (5,000 assumed); Workers/D1 usage per user (₹4.64 assumed);
BYOK adapters and server forced alignment (no provider called, no keys by rule); R2 not yet enabled on the account;
presigned multipart flow, lifecycle rules and quota reconciliation are design only here (web/engine agents own the code);
store tax handling per country; plan mix and conversion.
