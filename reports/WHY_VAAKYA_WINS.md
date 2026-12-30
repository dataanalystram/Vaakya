# Why Vaakya wins — and where FluxoCut still wins (honest head-to-head, 2026-12-23 23:50 GMT)

Rules for this page: FluxoCut facts come only from its **public pages** (https://fluxocut.com, /pricing re-read today,
/plugins, /privacy, /terms) and one normal-user UI session (reports/FLUXOCUT_APP_OBSERVATION.md, evidence E1–E8 in
reports/COMPETITOR_FEATURE_MAP.md). Vaakya numbers are **measured in this repo** or marked. Status tags:
✅ built + tested · 🧩 partly built · 📐 designed / priced, **not yet tested in code** · ⏳ later stage.
Nothing here may be published as marketing copy until every 📐 line it relies on turns ✅.

## 1. Scorecard
| area | FluxoCut (public) | Vaakya | who wins today |
|---|---|---|---|
| Price, entry | Feel It ₹15 once: 3 caption min | Starter ₹15 once: 20 min (web) | **Vaakya** 📐 (priced; billing not live) |
| Price per minute (web) | ₹5.00 / 4.60 / 3.32 / 1.95 / 1.62 (caption minutes only; trim is a separate smaller budget) | ₹0.75 / 1.31 / 1.66 / 1.07 / 0.75, one pool for captions + trim + cloud export | **Vaakya** 📐 — 1.75–6.7× the minutes for ≤ the price on every tier |
| Free plan | 2 caption min **lifetime**, 720p, watermark, 1 device | 10 min **every month**, 1080p, no watermark, SRT/VTT, 2 devices, 1 GB cloud | **Vaakya** 📐 |
| Cloud storage | none — projects live in one browser; clearing storage loses work (E5, E7) | 1 / 2 / 10 / 25 / 50 / 100 GB + 100 GB add-ons; stated retention; multi-GB resumable uploads | **Vaakya** 📐 (R2 not yet enabled; upload flow being built by web agent) |
| Devices | 1 (Free, Feel It, Week) / 2 / 3 / 5; blocking "Device limit reached" modal with 6 removals/month | 2 / 2 / 3 / 3 / 5 / 8, no blocking modal | **Vaakya** 📐 |
| Max upload | "up to 2 GB" per file (E7) | 2 GB Free → 50 GB Studio (R2 multipart, ≤4.995 TiB technical limit) | **Vaakya** on paid 📐; tie on Free |
| Export resolution | Free 720p30 WM; 1080p on passes; 1080p60 Editor; 4K Pro; 4K60 Max | 1080p30 Free/Starter; 1080p60 Week/Creator; 4K60 Pro/Studio (rendered on device; cloud export 1080p30) | **Vaakya** on Free/Pro; **FluxoCut** if a user needs *cloud-rendered* 4K (we only render 4K on device) |
| Export formats | video + .srt (SRT paid, Week Pass+) | MP4/MOV/WebM (+HEVC Pro+), SRT/VTT/TXT free, ASS + word JSON, audio-only, captions-only alpha (ProRes 4444 / VP9 alpha) | **Vaakya** — SRT/VTT/ASS/JSON ✅ (engine tests), video containers/alpha 🧩 (render crate tests ProRes4444/VP9-alpha ✅; MOV/HEVC/audio-only 📐) |
| Caption templates | 65 styles + "None" (66 entries) (E1, E7) | **71 original styles** in 9 groups (render crate; test asserts ≥60, no competitor names, tofu check across 11 scripts) | **Vaakya** on count ✅ (quality not yet user-tested) |
| Fonts | **1,942** Google Fonts + custom upload (Week Pass+; 10/20/40 custom fonts by tier) | 221 licence-verified OFL/Apache families downloaded (launch ≤200), Noto for every Indic script + per-script fallback; custom fonts 1/2/5/25/60/200 | **FluxoCut** on raw count; **Vaakya** on Indic coverage guarantee and custom-font allowance |
| Multi-track editor | single video lane V1 + A1 + caption lane; split/delete/undo, transform, behind-subject, text/camera tracking (E7) | CapCut-style lanes (video/audio/music/text/caption), music library + upload, speed/fade/ducking, overlays, transitions, filters, keyframes (R12) | **FluxoCut today** (theirs ships; ours is 📐 — only the cost of a multi-track render is measured: 0.268× RT on a contended 2 vCPU box) |
| Behind-subject / face tracking | yes (E7) | ⏳ | **FluxoCut** |
| Editor plugins | Premiere Pro, After Effects, DaVinci Resolve — free on all plans (E3, /pricing) | ⏳ Stage C | **FluxoCut** |
| MCP / AI-agent editing | none found on public pages | MCP server so Claude or any MCP client can edit projects; per-user API keys with scopes (Free: read; paid: full) | **Vaakya** 📐 (API-key collection exists in Payload; MCP server not tested) |
| Bring-your-own-key / local models | none found; FluxoCut sends audio to its own "speech-recognition partner" + "language-model provider" (E5) | BYOK: Groq, Gemini, Deepgram, ElevenLabs, AssemblyAI, Sarvam, OpenAI, or local Ollama / built-in whisper.cpp; **BYOK jobs don't use your minutes** (Free: 600 BYOK min/month) | **Vaakya** 📐 (policy + pricing done; adapters NOT TESTED, no keys used by rule) |
| Privacy | third-party ASR + LLM; iOS keeps a 48 h video copy (E5, E7) | local Rust transliteration (no LLM by default); captioning uploads audio only (1.9 MB/min); BYOK keys in device keychain; zero-egress R2 | **Vaakya** 🧩 (translit ✅; upload path 📐) |
| Help / onboarding | 6-step coachmark tour | skippable tour + always-on "Help / Show me", every-button e2e test (R10) | 📐 |
| Platforms | web (+ desktop plugins) | web + iOS + Android + desktop (Tauri, shared Rust engine) | 📐 |

## 2. Accuracy — measured numbers only
All on our box (aarch64, 2 vCPU, no GPU). Sources: reports/ASR_QUALITY.md, reports/data/asr_indic_*.json, ASR_INDIC_NOTES.md.

**a) The one head-to-head clip — FluxoCut wins.** `benchmark_inputs/hindi_test_clip.mp4` is verified espeak-ng
synthetic Hindi (sample-identical re-synthesis for 0–5.6 s).
| system | Roman WER (lower is better) |
|---|---|
| **FluxoCut** (observed UI output) | **0.00** |
| Vaakya: whisper-Hindi2Hinglish-Apex fine-tune (Apache-2.0, q5_0) | 0.35 (0.25 with spelling-folded "loose" metric) |
| Vaakya: whisper large-v3-turbo → our transliterator | 0.85 (native WER 0.59) |
| Vaakya: IndicConformer CTC / RNNT → transliterator | 0.85 / 0.85 (native 0.66 / 0.76) |
| Vaakya transliterator alone, given the exact native text | 0.15 (vidiyo≠video, toh≠to, chalie≠chaliye) |
Honest reading: on robotic synthetic speech every model we run is poor; FluxoCut's pipeline handles it perfectly.

**b) Real human speech (Google FLEURS test, CC-BY-4.0; 31 clips, 349 s) — FluxoCut NOT measured.**
| lang (clips) | IndicConformer CTC native WER | RNNT native WER | CTC Roman WER* |
|---|---|---|---|
| Hindi (12) | **6.4%** | 7.1% | 10.7% |
| Bengali (5) | **2.9%** | 3.3% | 10.5% |
| Marathi (5) | 8.7% | **6.3%** | 12.5% |
| Telugu (4) | 1.9% | **1.3%** | 10.9% |
| Tamil (5) | 39.7% | 43.5% | 53.2% — one 25 s clip whose audio repeats the sentence ~2.5× (not listened); excluding it is NOT done here |
\*Roman reference = our transliterator applied to the FLEURS native text (not a human-written Roman reference), so
Roman WER mixes ASR error with spelling-convention differences. Speed: CTC **20.3× real time**, RNNT 10.5× on 2 CPU cores.
For context, the IndicVoices paper reports Whisper Hindi WER 34.0 vs IndicConformer 15.0 (https://arxiv.org/html/2403.01926).
**What we can claim:** strong native-script accuracy on read human speech in hi/bn/mr/te with a free MIT model on CPU.
**What we cannot claim yet:** that we beat FluxoCut on real speech — they were not run on FLEURS (that needs their
UI and minutes; a fair test is a planned Stage B task), and 31 clips is a small sample.

**c) English:** whisper turbo 2.2% WER on a human LibriVox poem span; small 4.4% (FluxoCut not measured).
**d) Word timing:** our Whisper token timestamps 186–498 ms onset error on a fixture; CTC alignment is the fix (in
progress). FluxoCut claims "every word lands on the millisecond" — not measured by us.
**e) Transliteration gold set:** 90.4% word accuracy first run (208 words, 11 languages, agent-authored, not
native-validated) — not comparable to FluxoCut (no shared set).

## 3. Price per minute and storage, side by side (web, ₹ incl. GST)
| tier | FluxoCut | ₹/caption-min | Vaakya | ₹/pool-min | Vaakya cloud storage |
|---|---|---|---|---|---|
| Entry | Feel It ₹15 → 3 min | 5.00 | Starter ₹15 → 20 min | 0.75 | 2 GB |
| Week | Week Pass ₹69 → 15 min | 4.60 | Week Pass ₹59 → 45 min | 1.31 | 10 GB |
| Monthly | Editor ₹299 → 90 (+30 trim) | 3.32 | Creator ₹249 → 150 | 1.66 | 25 GB |
| Monthly+ | Editor Pro ₹469 → 240 (+90 trim) | 1.95 | Pro ₹449 → 420 | 1.07 | 50 GB |
| Monthly max | Editor Max ₹969 → 600 (+220 trim) | 1.62 | Studio ₹899 → 1,200 | 0.75 | 100 GB (+100 GB add-ons ₹349) |
| Top-up | ₹49 → +120 trim-only | 0.41 | ₹49 → +120 captions or trim | 0.41 | — |
Every plan stays profitable at worst case on web, Play, Apple 15% and Apple 30% (lowest 10.6%; reports/COST_AND_PRICING.md §5).
In-app prices are higher (₹29/79/299/599/1,199) to cover store fees; FluxoCut sells on the web only.

## 4. Where FluxoCut still wins (today)
1. **Accuracy on the only shared test clip** (Roman WER 0.00 vs our best 0.35).
2. **A shipping, polished editor** with behind-subject captions, text tracking and face/camera tracking; ours is not built yet.
3. **Editor plugins** (Premiere Pro, After Effects, DaVinci Resolve) free on every plan — we have none until Stage C.
4. **Font count**: 1,942 vs our curated ~200.
5. **Proven at scale**: "50K+ users", 4.5/5 rating (their claim), live payments; we have no users, no live billing.
6. **Cloud-free privacy for media at rest**: FluxoCut keeps projects only in the browser (a weakness for multi-device,
   but nothing to breach server-side); our cloud storage must be secured and retained correctly.
7. **82 languages listed in one picker** with Roman output for 14 Indian languages — we cover 15 for Roman and ~99 via
   Whisper, but per-language quality on real speech is measured for only 5 Indic languages.

## 5. Claims NOT yet tested in code (must not be marketed until ✅)
Multi-track editor and music library; MCP server; BYOK adapters (no provider called); storage quotas, presigned
multipart uploads, retention lifecycle and grace deletion; multi-device sync; cloud export and device export at 4K60;
MOV/HEVC/audio-only exports; app-store billing; devices/sessions policy; real-speech head-to-head against FluxoCut;
render cost on an uncontended box and at 4K; Tauri iOS/Android builds.

## 6. Wider market (2026-12-27)
Sources: research/COMPETITORS.md (public pages only, every fact with URL, all read 2026-12-27; "n/s" = not stated on
the vendor's own pages). Vaakya column repeats the status tags above — most Vaakya cells are 📐, competitors' are live.

**Correction to §1:** the "MCP" and "BYOK" rows say Vaakya wins — that is true **only against FluxoCut**. In the wider
market Submagic and Kapwing already ship live MCP servers, and Captixa already ships BYOK (Groq/OpenAI/Deepgram) plus
offline Whisper and Hinglish. Neither may be marketed as unique.

### 6.1 Comparison table
| | Indic langs (transcribe) | Hinglish / Roman | → English subs | Styles (claimed) | Editor | Price (entry → top) | Free tier | API / MCP | BYOK | Platforms |
|---|---|---|---|---|---|---|---|---|---|---|
| **Vaakya** | 15 Roman (incl. sa); ~99 via Whisper; real-speech WER measured for 5 | ✅ native/roman/both (translit ✅) | 🧩 Whisper flag, not in API | 71 ✅ | multi-track 📐 | ₹15/20 min → ₹899/1,200 min 📐 | 10 min/mo 📐 | MCP 📐 | ✅ policy / adapters NOT TESTED | web+iOS+Android+desktop 📐 |
| FluxoCut | 14 | ✅ | ✅ | 65 | single lane + tracking ✅ | ₹15/3 → ₹969/600 | 2 min lifetime | none | none | web + NLE plugins |
| Submagic | 12 (+ne, sa, sd in help list) | ❌ (own page says no Hinglish) | ✅ | 35+ / 43 Iris styles | AI-first, no timeline | $19 (15 videos) → $69 (100 videos) | 3 short videos | API + **MCP live** | n/s | web, iOS, Android |
| CapCut | Hindi named; 49 langs | n/s | ✅ (bilingual) | n/s | full multi-track | free → Pro $19.99 | yes | n/s | n/s | mobile/desktop/web — **reported blocked in India** (3rd-party) |
| Captions | 14 + Hinglish | ✅ Hinglish listed (script n/s) | ✅ | n/s (gallery) | AI edit, dub, lipdub | Max $29.99 → $279.99 (credits) | 200 credits, **no export** | API ✅; MCP docs-only | n/s | iOS, Android, web |
| VEED | 16 (hi ta te kn ml mr gu bn pa ur or as ne sd sa ks) | n/s | ✅ 50+ (metered) | n/s | full editor | €11–22 → €23.50–47 /seat | 10 min/mo, watermark | API ✅; MCP (avatars only) | n/s | web, iPhone |
| Zeemo | 10 (no te ml pa or as) | n/s | ✅ 124+ | n/s | caption editor + gen-AI | $8 → $16.07/mo (yearly) | 120 credits/yr, 1-min | API "coming soon" | n/s | web, iOS, Android |
| Vrew | none found (ko/en/ja/es/zh per 3rd-party) | n/s | ✅ 100+ | n/s | text-based editing | $118.99 → $295.99 /yr | **200 transcription min/mo** | n/s | n/s | Mac/Win/Linux + web |
| Kapwing | 15 + Hinglish (hi-EN) | ✅ as recognition variant (script n/s) | ✅ 60–100+ | n/s | full multi-track, collab | **$16 → 1,000 min/mo**; $50 → 4,000 | 10 min, watermark | **MCP live** (all users) | n/s | web |
| SubtitleBee | Hindi (others n/s) | n/s | ✅ 120+ | 5–30 font styles | subtitle editor | $19/240 min → $129/3,600 | 10 min, no download | n/s | n/s | web |
| Simplified | n/s | n/s | ✅ 30+ | n/s | marketing suite | $19/mo (annual) | trial | n/s | n/s | web |
| AutoCap | 11 + en | ✅ | ✅ | **97** | editor on ₹699+ | ₹399/90 → ₹1,499/480 | 2 min/mo, 60 s | n/s | n/s | web |
| CapEase | 10 scripts | ✅ (Tanglish, Telugish…) | ✅ 32 | **94** + 88 Indic fonts | Auto Trim, speakers, crop | ₹299/120 → ₹1,999/1,500 | 3 min/mo | n/s | n/s | web |
| Captik | 10 + en | ✅ | ✅ | **100** + 1,150 motion graphics | AI Edits, behind-you, camera tracking, clips | ₹349/69 → ₹1,499/310 (+GST) | 2 min | n/s | n/s | web, Android, NLE plugins |
| DesiCaptions | 11 | ✅ | ✅ | 32 | transcript editor | ₹299/120 → ₹1,499/600 | 2 min | n/s | n/s | web + Premiere ext. |
| Captixa | 14 South Asian / 100 | ✅ Hinglish, Roman Urdu | ✅ (own key) | **128** | caption editor, jump cuts, batch | $9.99/30 d, $59/yr, **$99 lifetime** | 5 videos/day × 2 min (local) | n/s | ✅ **shipping** + offline Whisper | Windows, macOS |

### 6.2 Where competitors beat us today (specific, honest)
1. **MCP is not a differentiator.** Submagic (https://api.submagic.co/mcp, live since 2026-05-06) and Kapwing
   (https://www.kapwing.com/mcp, open to all users since 2026-10-12) let Claude/ChatGPT caption, dub, clip and export
   today. Ours is untested (📐). Best we can say: first MCP with Indic Roman captions — and only once it is ✅.
2. **BYOK + offline is already shipped by Captixa**: Groq/OpenAI/Deepgram keys stored locally, offline Whisper Large V3
   Turbo, Hindi→Hinglish word-by-word, 128 presets, 4K + transparent ProRes 4444, SRT/VTT/ASS — for $59/yr or $99
   lifetime. Its free tier (5 videos/day, local) out-gives our 10 min/month for anyone with a PC. Our BYOK adapters are
   NOT TESTED; our edge would be mobile + web + Indic-specific models (IndicConformer) + cloud storage, not BYOK itself.
3. **Hinglish/Roman is table stakes in India.** AutoCap, CapEase, Captik, DesiCaptions, Captixa, Captions (Hinglish
   language), Kapwing (hi-EN variant) and ≥8 smaller sites all offer it. "The only Hinglish tool" copy is dead on arrival.
   Our measurable angle must be quality (WER on real speech) and dual-script output, which we have not yet benchmarked
   against any of these.
4. **Template counts:** Captixa 128, Captik 100 (+1,150 motion graphics), AutoCap 97, CapEase 94 all exceed our 71.
   We only beat FluxoCut (65), DesiCaptions (32) and Submagic (35+). CapEase also ships 88 fonts with faces for every
   Indian script — directly overlapping our "Indic font coverage guarantee".
5. **Price per minute at the low end is close, not crushing.** CapEase Studio is ₹1.33/min (₹1,999/1,500) vs our Studio
   ₹0.75 and Pro ₹1.07; Kapwing Pro is $16 for 1,000 auto-subtitle minutes plus 200 GB storage and 4K; VEED paid plans
   are unlimited (50 h fair use). Our "1.75–6.7× the minutes" claim holds vs FluxoCut/AutoCap/Captik, **not** vs Kapwing
   or VEED, and only ~1.2–1.8× vs CapEase.
6. **Free tiers:** Vrew gives 200 transcription min/month free; Kapwing 10 min; Captixa effectively unlimited local.
   Our 10 min/month beats the Indian web tools (2–3 min) but not Vrew or Captixa.
7. **Editors that ship today:** Captik (keyframes, camera tracking, behind-you, AI Edits, clips from 3-h videos),
   Kapwing/VEED/CapCut (full multi-track, collaboration), CapEase (Auto Trim with per-cut reasons, speaker colours).
   Our multi-track editor is 📐.
8. **Platforms and distribution:** Captik already has an Android app and Premiere/AE/Resolve plugins; Submagic, Captions,
   Zeemo have iOS + Android apps; DesiCaptions has a Premiere extension. Our iOS/Android/desktop builds are 📐 and we
   have no NLE plugin until Stage C.
9. **Language breadth on real speech:** VEED transcribes 16 Indic languages incl. Kashmiri and Sanskrit; Kapwing 15 +
   Hinglish; Captions 14 + Hinglish. We have measured real-speech quality for only 5 (hi, bn, mr, te, ta — Tamil poor).
10. **Translation & dubbing:** Captions dubs/lipdubs into Hindi, Hinglish, Tamil; Submagic dubs into Hindi; VEED 50+
    translation targets. Our translate→English is a Whisper flag not exposed in the server API (🧩); no dubbing.
11. **Scale and proof:** Submagic "4M+", Kapwing "35 million creators", Captik "2.5L+ users / 4,700+ paying" (all their
    claims). We have zero users and no live billing.

### 6.3 Where Vaakya can still credibly win (once the 📐 items turn ✅)
- **One product across web + iOS + Android + desktop with cloud storage and Indic Roman/native/both** — no competitor
  among the pages read today combines (CapCut has the platforms but no stated Hinglish and is reported blocked in India) all four platforms with dual-script output (Captik lacks iOS today; Captixa is desktop-only;
  Submagic/Captions have no Hinglish transliteration).
- **Cheapest INR per minute among Indian-focused tools** (₹0.75–1.66 vs ₹1.33–5.06), one pool for captions + trim.
- **Indic-specialised ASR (IndicConformer, measured 1.3–8.7% native WER on FLEURS hi/bn/mr/te)** — none of the vendor
  pages read on 2026-12-27 publish an Indic WER figure (only headline claims such as Kapwing "99%", Zeemo "98%", SubtitleBee "95%"); a public, reproducible benchmark against AutoCap/CapEase/Captik/Submagic would be a real moat.
- **BYOK on mobile + web** (Captixa's BYOK is desktop-only) with "BYOK minutes don't count".
- **MCP + Indic**: neither Submagic's nor Kapwing's MCP advertises Hinglish/Roman output.
Gaps to close first: benchmark vs ≥3 Indian tools on real Hinglish speech; ship MCP + BYOK adapters with tests; reach
≥95 styles or stop competing on count; Android app before iOS (Captik precedent).
