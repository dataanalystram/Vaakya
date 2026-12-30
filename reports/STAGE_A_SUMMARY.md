# Vaakya — Stage A summary (2026-12-23)

Working name "Vaakya" is one constant per half (`engine/crates/vaakya-core/src/config.rs::PRODUCT_NAME`,
`web/src/lib/product.ts::PRODUCT_NAME`, env override on web). Clean-room record: `reports/CLEANROOM.md`.
Crash-safe progress log: `reports/STAGE_A_NOTES.md`.

## 1. What is built (Stage A)
- **Rust engine** (`engine/`, Cargo workspace) — all processing in Rust:
  - `vaakya-core`: ffmpeg decode → 16 kHz PCM, adaptive energy VAD, Indic → Roman transliteration for 15
    languages (ISO + colloquial "Hinglish-style", script detect/convert, gold-set evaluator), caption segmentation
    & line-breaking (chars/line, lines, CPS, durations, pause/sentence breaks, short-form max-words), Auto Trim
    (repeated takes, stutters, fillers incl. Indic, word-gap + **VAD-only long silences** [new today], reversible
    cuts, retiming, ffmpeg render), exports (SRT, VTT with word times, ASS karaoke, JSON), metering ledger.
  - `vaakya-asr`: whisper.cpp via whisper-rs (CPU; ggml tiny/base/small/turbo), FakeAsr, key-gated provider stub.
  - `vaakya-cli`: transcribe / trim / romanize / eval-translit / vad.
  - `vaakya-server` (axum): crash-safe file job queue (tmp→fsync→rename, requeue on restart), idempotency keys,
    bearer auth, media-root confinement, quota refusal before ASR, usage ledger, script guard, stateless editor helpers.
- **Payload CMS 3** (`web/`): users, plans, subscriptions, ledger, projects, media, payments; engine HTTP client;
  transcribe/sync service with exactly-once debits; Razorpay/Stripe webhook HMAC verification + test-mode stubs;
  Postgres (prod) / SQLite (dev). Plan seed now upserts (price changes propagate); Starter = ₹15.
- **Reports**: ASR_QUALITY.md, COST_AND_PRICING.md (+ unit_economics.xlsx/.csv), COMPETITOR_FEATURE_MAP.md,
  CLEANROOM.md, FONTS_AND_STYLES_PLAN.md, FLUXOCUT_APP_OBSERVATION.md (input), docs/ARCHITECTURE.md.

## 2. Gates & tests (exact, re-run 2026-12-23 ~04:05 GMT; `logs/gate_*.log`, `logs/gate2.log`)
| gate | result |
|---|---|
| `cargo fmt --all --check` | ✅ EXIT 0 (one diff introduced by today's trim fix was formatted, then re-checked clean) |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ EXIT 0 |
| `cargo test --workspace` | ✅ **47 passed, 0 failed** — vaakya-asr 1, vaakya-core 40 (39 + new `long_vad_silence_cut_even_when_word_timings_smear_over_it`), vaakya-server API 6 (incl. real whisper-tiny E2E and crash recovery); 0 doc tests |
| `cargo build --release` (cli + server) | ✅ |
| Payload ↔ Rust integration (vitest, real `vaakya-server` + whisper tiny, **Postgres**) | ✅ **7/7** in 9.3 s (`logs/payload_int_rerun.log`; SQLite run earlier 7/7, `logs/payload_int_sqlite.log`). Run from local-disk copy `/var/tmp/vw` (workspace FS makes node_modules imports hang) |

## 3. Measured numbers (details: ASR_QUALITY.md)
- **Speed, 2 vCPU aarch64, long-form (74.8 s):** tiny 21.4×, base 10.5×, small q5_1 2.54×, large-v3-turbo q5_0
  **0.42×** real time (short clips pay ~45 s per 30 s window on turbo).
- **English:** LibriVox poem-span WER tiny 8.8%, base 11.0%, small 4.4%, **turbo 2.2%**; espeak English 0% from base up.
- **Indic (espeak synthetic only):** all Whisper sizes poor (turbo: hi 0.69, mr 0.55, ta 0.33 WER; bn/gu/kn/ml/or ≈1.0);
  tiny/base often return the wrong script.
- **Hindi clip vs FluxoCut:** clip verified as espeak-ng Hindi (sample-identical re-synthesis for 0–5.6 s).
  FluxoCut Roman WER **0.00**; our best (turbo) native WER 0.59 / CER 0.27, Roman WER 0.85 / CER 0.32; our
  transliteration alone on the exact native text WER 0.15 / CER 0.04. **FluxoCut wins this clip today.**
- **Transliteration gold (208 words, 11 langs, agent-authored, not native-validated):** first run **90.4%** word
  accuracy (honest number; rules-only 83.7%), 63/81 sentences; after 3 generic fixes 92.8% on the *same* set (optimistic).
- **Auto Trim fixture:** filler + repeated take always removed; after today's VAD-silence fix time-recall 0.88–0.93,
  precision 0.96 (before: 0.61–0.66 / 1.00); 0.27 s overlaps the reference boundary (likely silent tail; not listened).
- **Word onset error (fixture):** 186–498 ms mean — needs DTW/CTC alignment.

## 4. Pricing outcome (details: COST_AND_PRICING.md)
Plain plans, one minute allowance for captions + trim, no credits. Web / app (₹, GST incl):
Free 10 min/mo (1080p, no watermark, SRT) · Starter ₹15/₹29 (20 min, 7 days) · Week ₹59/₹79 (45) · Creator
₹249/₹299 (150) · Pro ₹449/₹549 (420, 4K) · Studio ₹899/₹1099 (1200, 4K60) · Top-up ₹49/₹69 (+120).
Margin at **policy-worst** usage (100% use; GPU at 10% util; 10% capped Sarvam fallback; 100% LLM polish; 100%
server render; 7-day storage): **all paid plans positive on all channels** — lowest Top-up/web 26%, Studio/Apple-30%
33%; average-use margins 93–98%. CPU-only serving or uncapped hosted-API fallback would make Top-up/Studio
negative → GPU worker + 10% API cap are hard requirements. Break-even ≈ 108 paying users at ₹25k/month fixed.

## 5. NOT TESTED (Stage A)
Real human Indic speech; any GPU; IndicConformer / IndicWhisper / omniASR integration; any paid ASR/LLM API
(no keys, by rule); script-guard retry on a real wrong-script case; DTW/CTC word alignment; Auto Trim on real
Indic speech; translit for as/ne/sa/sd (no gold items); phone on-device inference (iOS/Android); Payload on
Cloudflare Workers/Hyperdrive/R2; real Razorpay/Stripe/App Store/Play payments; render cost per minute; burn-in
video export at plan resolutions; the 0.27 s trim boundary by listening.

## 6. Open risks
1. **Indic accuracy** is the product; today we lose to FluxoCut on the one real comparison. Mitigation: IndicConformer
   (MIT) + human test set before launch; capped Sarvam fallback.
2. GPU throughput/cost is an estimate (50× RT); if wrong by 3× margins still hold at average use but worst-case
   Studio/Top-up tighten — re-run `scripts/build_unit_economics.py` with measured numbers.
3. App-store fees (15–30%) and IAP rules force higher in-app prices; Apple has no alternative billing in India.
4. Payload R2 adapter is beta; Workers CPU limits for admin; Postgres via Hyperdrive untested.
5. Translit gold set is self-authored → need native-speaker validation per language.
6. FFmpeg licensing on mobile (LGPL build, platform encoders).
7. Abuse of the free 1080p/no-watermark tier (mitigated by account + Turnstile + fingerprint-lite; monitor).

## 7. Requirements recorded for Stage B/C (user, 2026-12-23) — no code yet
**R1 Minutes, not credits (03:49).** Plain plans with clear minute allowances; captions and trim share one allowance;
no "credits/tokens" wording; internal ledger allowed but user-facing unit = minutes. (ARCHITECTURE §2.2)
**R2 Profitable at worst case (03:49).** Every plan positive at worst-case usage on every channel — shown in
COST_AND_PRICING §5; keep the 10% paid-API cap and on-device render default.
**R3 Ship targets (03:49).** Web, iOS App Store, Android (Play + APK) via Tauri 2 sharing the Rust engine; on-device
whisper for English/offline, server ASR for Indic; Apple/Google fees and IAP rules modelled. (ARCHITECTURE §3)
**R4 Free/open resources (03:49)** with licence notes. (ARCHITECTURE §8; fonts in FONTS_AND_STYLES_PLAN.md)
**R5 Superset of FluxoCut + extras (03:49).** See §8 below.
**R6 Zero-egress hosting (03:53).** Cloudflare R2 + Workers/Pages + Access/Turnstile; GPU compute elsewhere;
Payload with R2 (S3/R2 adapter) + Postgres via Neon/Hyperdrive. (ARCHITECTURE §6, COST §6)
**R7 Best-accuracy ASR (03:53).** Ranked options + recommendation: IndicConformer primary, whisper turbo for
English/others, Sarvam Saaras v4 capped fallback. (ASR_QUALITY §6) Must beat FluxoCut on a human Indic set before launch.
**R8 Fonts & styles (03:53).** 150–200 curated OFL/free fonts incl. Noto for every Indic script, grouped (Gen Z,
retro/ancient, Egyptian-inspired, handwritten, editorial, …); colour systems (spectrum/gradient, duotone, neon,
earthy); all style names original. 221 candidates licence-verified. (FONTS_AND_STYLES_PLAN.md)
**R9 Sessions & trial (03:53).** Free trial per user; multi-device allowed, no harsh 1-device lock; abuse protection
via verified account + device-fingerprint-lite + Turnstile; always-visible minute meter; easy editor. (ARCHITECTURE §2.3)
**R10 UX quality (03:56).** Every button works and is covered by an automated e2e click-through test (no dead
buttons — Playwright suite enumerates every interactive element per screen and fails on no-op/handler errors);
search across tools, templates/styles and fonts; simple self-explanatory editor; short skippable first-run tour;
always-available "Help / Show me" button that replays the tour and explains each tool in one line on hover/tap
(tooltips + contextual help panel); responsive layouts for web, iOS and Android.
**R11 "Get to know you" onboarding (04:00).** Playful 4–5 tappable-card screens with progress dots and skip on every
step: age band, gender (incl. prefer not to say), role (creator/influencer, editor, agency, educator, business,
student, other), what they make, main languages, how they heard of us, optional follower range. All optional;
explicit consent text; India DPDP Act 2023 + GDPR (purpose limitation, deletion on request, no selling); under-18
handling (parental consent per DPDP s.9; under-13 blocked). Stored in a Payload `user-profiles` collection; admin
analytics dashboard (counts by age band, role, language, source, plan conversion; k-anonymity ≥ 10); personalise
default language/script and style suggestions. (ARCHITECTURE §2.4)
**Earlier standing rules:** all processing in Rust; Payload only for accounts/plans/billing/admin/content; no Python
in product; premium, original, non-"AI slop" UI; no FluxoCut names/text/layouts/branding.

## 8. Feature superset plan (FluxoCut parity + our extras)
| area | parity (their feature) | our extra |
|---|---|---|
| Languages | 82 langs, 14 Indian, Native/Roman/Translate | 15 Roman-capable incl. Sanskrit; native + Roman **both in one job**; spelling control; script guard |
| Captions | word timing, max words, delay, fill gaps, split/delete, per-word style | CPS/chars-per-line limits, balanced lines, anti-orphan; dual-script SRT; ASS karaoke + word JSON |
| Styles/fonts | 65 styles, 1,942 Google fonts, custom font (paid) | ~65+ original styles, 150–200 curated fonts incl. every Indic script with tofu check; 1 custom font free; searchable |
| Auto Trim | silences, fillers (incl. matlab), repeats, restore | VAD-confirmed silences even when ASR smears; confidence per cut; one allowance with captions |
| Export | video, SRT (paid), 720p watermark free | **SRT/VTT free**, **1080p no-watermark free trial**, 4K on Pro/Studio |
| Devices/storage | 1 device on free, browser-only storage | **multi-device**, **cloud sync** of projects, local-only mode optional |
| Privacy | third-party ASR + LLM | local ASR + Rust translit by default; zero-egress storage; DPDP/GDPR consent flows |
| Platforms | web + editor plugins | web + **iOS + Android** apps + desktop (Tauri), plugins Stage C |
| Help | 6-step tour | skippable tour + always-on "Help / Show me" with per-tool explanations; no dead buttons (e2e) |

## 9. What Stage B needs (next)
1. **Indic ASR upgrade:** IndicConformer-600M via ONNX Runtime in `vaakya-asr`, GPU worker, CTC/RNNT word
   alignment; licensed human test set (IndicVoices/Kathbath) + native-validated translit gold; loanword lexicon.
2. **Style renderer:** Rust style spec → ASS (ffmpeg/libass burn-in) and wasm preview from the same layout code;
   font pipeline with per-script fallback + tofu test; ~65 original styles; colour systems.
3. **Premium, non-"AI slop" UI:** editor (timeline, captions, trim review, styles/fonts search, help system, tour),
   responsive web + Tauri mobile layouts, Playwright click-through suite (R10).
4. **Accounts & billing UI:** sign-up/sign-in (email OTP, Google, Apple), onboarding profile (R11), plans page,
   minute meter, Razorpay checkout; App Store/Play receipt verification design; collapse ledger to one `minutes` balance.
5. **Hosting:** Payload on Workers + Neon/Hyperdrive + R2; engine on GPU pod; Turnstile + Access.
Out of scope until Stage C: plugins (Premiere/AE/Resolve), translation beyond English, real payments, zip/release.

## 10. Files written/changed this session
reports/ASR_QUALITY.md, COST_AND_PRICING.md, STAGE_A_SUMMARY.md, FONTS_AND_STYLES_PLAN.md (new);
COMPETITOR_FEATURE_MAP.md, CLEANROOM.md, STAGE_A_NOTES.md, unit_economics.xlsx/.csv (updated);
reports/data/{asr_small-q5_1,asr_large-v3-turbo-q5_0,hindi_clip_models,hindi_clip_reference,trim_eval,font_candidates.csv,unit_economics_cost_per_min.csv,asr_summary.md};
docs/ARCHITECTURE.md; engine/crates/vaakya-core/src/trim.rs (VAD-only silence cuts + test);
web/src/lib/plans-seed.ts (Starter ₹15, upsert); scripts/{verify_hindi_clip,measure_hindi_clip,measure_trim,summarize_asr,check_fonts,build_unit_economics}.py;
research/gf_{ofl,apache,ufl}.txt; logs/{gate_fmt,gate_clippy,gate_test,gate2,build_rel3,measure_chain,payload_int_rerun}.log.

## R12 (user, 2026-12-23 23:19)
- Every UI button wired to a real backend (Payload + Rust engine) and the Cloudflare backend; smooth, no dead ends; build and test everything; fix issues autonomously.
- Multi-track editor like CapCut: video/audio/music/text/caption lanes, add music (royalty-free library + upload), split/trim/speed/volume/fade/ducking, overlays, transitions, filters/colour, aspect/resize, keyframes basics.
- MCP server so users can connect Claude (or any MCP client) to edit their projects, plus full manual editing.
- Export options: resolutions/fps/bitrate/quality presets, MP4/MOV/WebM, SRT/VTT/ASS/TXT, captions-only alpha, audio-only.
- More templates/themes and font styling themes than FluxoCut (they have 66 templates, 1,942 fonts listed).
- Per-plan cloud storage quotas; projects kept per retention policy; multi-GB uploads (resumable multipart to R2), large-file edge cases (quota exceeded, interrupted uploads, unsupported codecs, long videos, VFR, HDR, rotation).
- Pricing must stay profitable including storage; final comparison report: why Vaakya beats FluxoCut (features, accuracy with numbers, pricing, honestly listing where it does not).
