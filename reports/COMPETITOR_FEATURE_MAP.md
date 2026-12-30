# Competitor feature map — FluxoCut (public behaviour only)

Method (adapted from REA, https://github.com/morluto/rea @ 0102260): every claim cites an **evidence record**;
we keep **observations** (what a source literally shows), **inferences** (our reading, marked ⟂) and
**unknowns** (open questions) separate, and every "match/beat" row is an obligation we can later verify against
our own build. Evidence was gathered only from public pages and a normal-user UI session (see CLEANROOM.md).
Their template/style names are never reused.

## Evidence records
| id | source | date | kind |
|---|---|---|---|
| E1 | https://fluxocut.com/ (home, FAQ) | 2026-12-23 | public page |
| E2 | https://fluxocut.com/pricing | 2026-12-23 | public page |
| E3 | https://fluxocut.com/plugins | 2026-12-23 | public page |
| E4 | https://fluxocut.com/changelog (Web v1.0–v1.4, Jul–Aug 2026) | 2026-12-23 | public page |
| E5 | https://fluxocut.com/privacy (v2026-09-14) | 2026-12-23 | public page |
| E6 | https://fluxocut.com/terms (2026-11-20) | 2026-12-23 | public page |
| E7 | reports/FLUXOCUT_APP_OBSERVATION.md — logged-in UI observation as a normal user (email 6-digit-code sign-in, free plan, no devtools, no network inspection, no bundle access) | 2026-12-23 | UI observation |
| E8 | FluxoCut's Hinglish output for our clip `benchmark_inputs/hindi_test_clip.mp4` (in E7) | 2026-12-23 | UI observation |

Legend for "Vaakya status": ✅ built+tested in Stage A · 🧩 partial · 📐 designed (spec only) · ⏳ later stage.

## A. Languages & transcription
| # | Their feature (observation) | Evidence | How we match | How we beat | Vaakya status |
|---|---|---|---|---|---|
| A1 | 82 languages (14 Indian + 68 intl), auto-detect | E1, E7 | whisper.cpp large-v3-turbo covers ~99 languages, auto-detect | expose all Whisper languages; per-language quality badges from our own measurements | ✅ ASR (auto/forced) · ⏳ language list UI |
| A2 | 14 Indian: Hindi, Telugu, Tamil, Kannada, Malayalam, Bengali, Marathi, Gujarati, Punjabi, Odia, Assamese, Urdu, Nepali, Sindhi | E7 | same 14 in `Lang` | +Sanskrit (15); Roman for all 15 incl. Assamese/Nepali/Sindhi | ✅ translit for 15 |
| A3 | Output toggles Native / Roman (relabels to "Hinglish" etc.) / Translate | E7, E4 (v1.4 real Roman names) | `script: native|roman|both`, `translate` flag | **both at once** (dual-script SRTs in one job), user spelling control (`long_vowels`), own neutral labels "Hindi (Roman)" | ✅ native/roman/both · 🧩 translate→English via Whisper flag (not exposed in server API) · ⏳ other targets |
| A4 | Two-pass: "Transcribing…" then "Transliterating 1/1…" | E7 | — | single pass: Rust transliteration in microseconds, no second network round-trip | ✅ |
| A5 | Transcript sent to third-party ASR; transliteration/translation/Auto Trim text sent to an LLM provider | E5 | — | **all local by default** (no third-party AI), optional key-gated providers; cheaper + privacy claim | ✅ local ASR/translit · 📐 adapters |
| A6 | Wrong-script result → user-approved retry on a second engine | E5 | — | automatic **script guard** retry with native-script prompt + warning | ✅ (logic) · NOT TESTED on a real wrong-script case |
| A7 | Word-level timing ("every word lands on the millisecond") | E1 | whisper.cpp token timestamps, one word per segment | DTW alignment planned; we publish measured onset error | ✅ (measured, see ASR_QUALITY) · 📐 DTW |
| A8 | Audio-only input → captions on chosen background colour; V1 eye toggle | E1, E4, E7 | ffmpeg decode of audio-only; background colour field on project | ⏳ render with colour/alpha (ProRes 4444 / WebM alpha for keying) | 🧩 (audio input ✅, render ⏳) |
| A9 | Caption usage metered by submitted audio duration; partial regeneration of split layers meters only that part | E6 | ceil-seconds metering of submitted audio | engine refuses *before* ASR if over quota (no charge for failed job); idempotent debits | ✅ |

## B. Captions editing & styling
| # | Observation | Evidence | Match | Beat | Status |
|---|---|---|---|---|---|
| B1 | Max words per caption (default 6), "Intelligent captions" switch | E7 | `SegmentParams.max_words` + smart segmentation | real constraints: chars/line, lines, CPS, min/max duration, pause & sentence breaks, anti-orphan, balanced lines (they expose no char limit — E7) | ✅ |
| B2 | Caption delay (all/selected), Fill gaps, Reset to original, Regenerate | E7 | stateless `/v1/segment` + timing ops | ⏳ UI | 📐 |
| B3 | Split at playhead, delete, undo/redo, multi-select timeline | E7 | ⏳ editor | ⏳ | ⏳ |
| B4 | Per-word select & style (font, colour, glow, shine, uppercase) | E4 v1.3, E7 | word-indexed cues (`first_word/last_word`) in all outputs | ⏳ style spec per word | 🧩 data model ✅ |
| B5 | Text styling: size, weight, x/y, line/word/letter spacing, base+highlight colours, uppercase/capitalise, shadow, glow, stroke, blend, shine, pill highlight, auto-fit, presets | E4, E7 | Stage B Rust style engine (ASS + wasm preview from one spec) | preview == export by construction; safe-zone-aware auto-placement | ⏳ |
| B6 | 65 styles (+None = 66 entries) with per-template animation dropdown | E1, E7 | original style library | **original designs**, open style JSON (import/export/share), no name reuse | ⏳ |
| B7 | 1,942 fonts (Google Fonts) + custom upload (paid, stored locally) | E1, E2, E7 | Google Fonts index + local custom fonts | include Indic-script fonts per language; font fallback check so Telugu/Tamil never tofu | ⏳ |
| B8 | Behind-subject captions, text tracking, camera (face) tracking | E7 | ⏳ segmentation/tracking models (Rust ort) | ⏳ | ⏳ |
| B9 | Reels safe zone, rule-of-thirds, centre snap guides | E4 v1.2, E7 | ⏳ UI | per-platform safe zones (Reels/Shorts/TikTok) | ⏳ |
| B10 | Transform panel (scale, w/h, x/y, rotate, opacity, crop, fit/fill) | E7 | ⏳ | ⏳ | ⏳ |
| B11 | 2-step new project: aspect 9:16/Original/1:1/4:5/16:9 + background colour | E7 | `projects.aspect` + `background` fields | ⏳ | 🧩 schema ✅ |

## C. Auto Trim
| # | Observation | Evidence | Match | Beat | Status |
|---|---|---|---|---|---|
| C1 | Removes silences/dead air | E1, E7 ("Silence" tab) | word-gap + VAD intersection, padding | VAD-confirmed cuts only; configurable pause/padding | ✅ |
| C2 | Fillers incl. Indian ("um, uh, matlab") | E1 | hard + soft lists, native script matched after romanisation | context-aware soft fillers (only when isolated), 9 Indic soft fillers | ✅ (but Whisper often omits fillers — measured, see ASR_QUALITY) |
| C3 | False starts / repeated takes; keeps best take | E1 | n-gram 2–8 + token-Levenshtein, keep later take | confidence per cut; reduplication guard | ✅ |
| C4 | Stutters | E1 FAQ | repeated short word / partial word | Hindi reduplication proposed-not-applied | ✅ |
| C5 | Every cut shown, one click restores; "Auto-trimmed" vs "Original" preview | E1, E7 | `Cut.active`, `/v1/trim/toggle`, `keep_segments`, `retime_words` | captions follow cuts automatically | ✅ engine · ⏳ UI |
| C6 | Needs speech ("won't guess") | E1 | same (trim needs words) | silence-only mode still works from VAD | 🧩 |
| C7 | Trim minutes metered separately and smaller than caption minutes (Editor 30 vs 90) | E2 | separate `trim_seconds` meter | **trim minutes = caption minutes** on every paid plan | ✅ metering · proposal |

## D. Export, storage, devices
| # | Observation | Evidence | Match | Beat | Status |
|---|---|---|---|---|---|
| D1 | Export video or .srt; SRT paid (Week Pass+) | E1, E2, E7 | SRT/VTT/ASS/JSON | **SRT/VTT on free plan too**; ASS karaoke + word JSON for editors | ✅ formats |
| D2 | In-browser export; free 720p30 watermarked; 1080p60 / 4K tiers | E2, E4, E7 | entitlement fields in `plans` | ⏳ render | 🧩 |
| D0 | Sign-in consent named a supabase.co domain (user observation 2026-12-23) | user | — | Cloudflare R2/Workers, zero egress (ARCHITECTURE §6) | 📐 |
| D3 | Projects stored only in browser storage; clearing storage loses work; iOS 48 h copy | E5, E7 | — | cloud project sync (transcripts/edits, small) + optional local-only mode | 🧩 schema ✅ |
| D4 | Device limit (1 on free/passes), 6 removals/month — on first login the app blocked use with a "Device limit reached" modal until a stale session was removed | E6, E7 | — | 2 devices even on free; no removal quotas; sessions listed in account settings, never a blocking modal | 📐 (plans.devices) |
| D6 | Custom font upload gated ("YOUR FONTS" labelled Week Pass+) | E7 | per-plan `customFonts` entitlement | 1 custom font even on Starter; Indic-script fonts free on every plan | 📐 (plans.customFonts) |
| D7 | Free caption allowance shown as "CAPTION TIME LEFT: 2 min" (lifetime, per E2/E6) | E2, E6, E7 | `credit-ledger` balance per meter | 10 min **per month** on Free | ✅ ledger · 📐 UI |
| D5 | Cloud render/import optimisation for phones (R2 + EU render server, delete after) | E5 | ffmpeg render worker | ⏳ | ⏳ |

## E. Plugins
| # | Observation | Evidence | Match | Beat | Status |
|---|---|---|---|---|---|
| E-1 | Premiere Pro & After Effects 2022+ (Win; macOS script); captions from timeline honouring trims/speed; AE editable text layers; plugins place unstyled captions | E3, E4 | UXP/CEP panel using our word JSON | styled AE layers from our style spec | ⏳ |
| E-2 | DaVinci Resolve 18+ free/Studio via script + SRT import | E3 | Resolve script importing SRT/ASS | ⏳ | ⏳ |
| E-3 | One account/balance; plugin sign-ins don't use a device seat | E3, E6 | same account model | offline desktop (Tauri) engine | 📐 |

## F. Pricing & commerce
| # | Observation | Evidence | Our counter (see COST_AND_PRICING.md) |
|---|---|---|---|
| F1 | Free ₹0: 2 caption min lifetime, 2 trim min, 720p watermark | E2, E6 | Free: **10 min per month** (captions + trim, one allowance), **1080p, no watermark**, SRT included, 2 devices |
| F2 | Feel It ₹15 once (3 min, 3 clean exports) | E2 | Starter ₹15 web / ₹29 in-app, once: 20 min, 7 days |
| F3 | Week Pass ₹69 (15 min) | E2 | Week Pass ₹59 web / ₹79 app: 45 min |
| F4 | Editor ₹299/mo (90 min, 30 trim) | E2 | Creator ₹249 web / ₹299 app: 150 min |
| F5 | Editor Pro ₹469/mo (240 min, 90 trim, 4K) | E2 | Pro ₹449 web / ₹549 app: 420 min, 4K |
| F6 | Editor Max ₹969/mo (600 min, 220 trim, 4K60) | E2 | Studio ₹899 web / ₹1099 app: 1200 min, 4K60 |
| F7 | Trim top-up +120 min ₹49 (never expires) | E2 | Top-up +120 min usable for captions **or** trim, ₹49 web / ₹69 app, never expires |
| F8 | Yearly = 10× monthly; buying a plan forfeits remaining allowance | E2, E6 | yearly 10×; **unused minutes roll into an upgrade (pro-rated)** |
| F9 | Razorpay (INR), Dodo Payments MoR (USD) | E5, E6 | Razorpay + Stripe adapters (test-mode stubs) |
| F10 | Creator affiliate 10% recurring | E4, E6 | ⏳ (out of Stage A scope) |

## G. Head-to-head on our clip (E8) — FluxoCut currently WINS
The clip's audio was identified (not guessed) as espeak-ng 1.52 Hindi synthesis: re-synthesising
"नमस्ते दोस्तों, आज हम एक नया वीडियो बना रहे हैं। तो चलिए शुरू करते हैं, matlab ये बहुत पसंद है" is
sample-identical for 0–5.6 s (window correlation 0.96–1.0); the last ~1.2 s is a close but unverified match
(`scripts/verify_hindi_clip.py`, `reports/data/hindi_clip_reference.json`).
- FluxoCut Hinglish: "Namaste doston, aaj hum ek naya video bana rahe hain. to chaliye shuru karte hain matlab ye
  bahut pasand hai" → word-for-word equal to the Roman reference (WER 0 after punctuation/case normalisation).
- Vaakya best (large-v3-turbo q5_0, CPU): native WER 0.59 / CER 0.27; Roman WER 0.85 / CER 0.32; 46.8 s compute for 6.9 s.
- Vaakya transliteration alone on the exact native text: WER 0.15 / CER 0.04 (vidiyo≠video, toh≠to, chalie≠chaliye).
Gap is mostly ASR on synthetic Hindi, plus loanword/spelling conventions in translit. Details: `reports/ASR_QUALITY.md` §4.

## H. Their weaknesses we design against (from E2, E5, E6, E7)
1. One device/session on free and passes; a blocking "Device limit reached" modal with a monthly removal quota (E6, E7).
2. Projects live only in browser storage on one device; clearing storage loses work (E5, E7 footer note).
3. Free = 2 min lifetime, 720p30 with watermark (E2, E6, E7).
4. SRT export paywalled (Week Pass+) (E2).
5. Custom fonts paywalled ("YOUR FONTS — Week Pass+") (E7).
6. Separate, smaller trim-minute budget (e.g. 90 caption vs 30 trim on Editor) and buying a plan forfeits the remaining allowance (E2, E6).
7. Two-pass generation ("Transcribing…" then "Transliterating 1/1…") with transcripts sent to an LLM provider for Roman output (E5, E7).
8. Caption layout control is "max words per caption" only; no characters-per-line or reading-speed (CPS) limit visible (E7).

## Unknowns (not establishable from public behaviour)
- U1 Which ASR vendor/model and which LLM FluxoCut uses (privacy page says "speech-recognition partner" and
  "language-model provider" only).
- U2 How their word timings are produced/aligned; actual timing accuracy.
- U3 Actual Auto Trim precision/recall and how fillers are detected when the ASR omits them.
- U4 Render pipeline internals (browser encoder), real export quality at each tier.
- U5 Yearly prices in INR (page shows "2 MONTHS FREE" toggle; terms say yearly = 10× monthly — not observed in UI).
- U6 Whether "82 languages" all support word-level timing equally.
