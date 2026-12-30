# Competitor raw notes — wider market (checked 2026-12-27)

Method: public web pages only (web_search + web_fetch / curl of public HTML). No sign-ups, no paid calls, no app
sessions. Every fact below carries its source URL; **all URLs were read on 2026-12-27** unless a line says otherwise.
"not stated" = not found on the official pages read. "(3rd-party)" = only a non-vendor page said it — treat as
unverified. Prices are list prices as shown to our fetcher (region may differ; CapCut and VEED say local prices vary).
FluxoCut facts are not re-collected here; they come from reports/FLUXOCUT_APP_OBSERVATION.md (UI session 2026-12-23)
and reports/WHY_VAAKYA_WINS.md (pricing re-read 2026-12-23).

Indic language codes used in tables: hi Hindi · bn Bengali · te Telugu · ta Tamil · mr Marathi · gu Gujarati ·
kn Kannada · ml Malayalam · pa Punjabi · or Odia · as Assamese · ur Urdu · ne Nepali · sd Sindhi · sa Sanskrit · ks Kashmiri.

---------------------------------------------------------------------------------------------------------------------

## 0. FluxoCut (baseline, from our own earlier notes)
- Indic: 14 (hi te ta kn ml bn mr gu pa or as ur ne sd) native or Roman; 82 languages total. Roman toggle relabels to
  "Hinglish" for Hindi. Translate toggle. (reports/FLUXOCUT_APP_OBSERVATION.md, 2026-12-23)
- Templates: 65 styles (+ "None"); fonts 1,942. Editor: single V1 + A1 + caption lane, transform, behind-subject, text &
  camera tracking, Auto Trim. Export video + .srt. Plugins: Premiere Pro, After Effects, DaVinci Resolve. Web only.
- Pricing: Free 2 caption-min lifetime … Editor Max ₹969/600 min (reports/WHY_VAAKYA_WINS.md §3).
- API/MCP: none found. BYOK: none found.

## 1. Submagic (submagic.co)
- Languages: "118 languages" (https://www.submagic.co/languages-supported); help article says "120+ languages and
  dialects" (https://care.submagic.co/en/article/what-languages-do-we-support-1odqila, updated 2026-11-15).
- Indic (official Hindi page https://www.submagic.co/auto-subtitle-generator/hindi): hi, mr, ta, bn, gu, kn, ml, pa,
  te, or, as, ur = 12. Help article also lists Nepali, Sanskrit, Sindhi among 52 added languages
  (https://care.submagic.co/en/article/new-52-languages-support-1qo3r75).
- Hinglish/Roman: **No.** Official page: "Submagic has no Hinglish option and does not convert Hindi into Roman
  letters." Hindi comes out in Devanagari. Bilingual modes: Tamil & English, Malay & English, Mandarin & English.
- Translate to English: yes ("Open Translate in the editor and choose English"); also English→Hindi captions/dub.
- Custom dictionary up to 1,000 entries (Hindi page).
- Templates: "35+ caption styles"; Iris AI editor "43 styles"; "Over 40 styles" (https://www.submagic.co/llms-full.txt).
  Custom templates: 3 (Pro) / 30 (Business) (https://www.submagic.co/pricing).
- Editor: AI-first ("There is no timeline to learn", transcript-based edits), Iris chat editor, B-roll, zooms, AI
  remove bad takes & silences, clean audio, eye-contact, hook title, Magic Clips (long→shorts), publish & analytics
  (llms-full.txt; pricing page).
- Export: 1080p30 (Starter) / 2K30 (Pro) / 4K60 (Business); SRT download "free" (llms-full.txt; pricing).
- Pricing (https://www.submagic.co/pricing): Starter $19/mo or €12/mo yearly (45 credits, 15 captioned videos, 2 min
  max/video); Pro $39 or €23 yearly (120 credits, 40 videos, 5 min); Business $69 or €41 yearly (300 credits, 100
  videos, 30 min, API 100 min/mo). Plans count **videos**, not minutes. API packs 250 min €57/mo … 10,000 min €1000/mo.
  INR price: "₹799/mo" appears only on a 3rd-party page (https://reeltopus.com/best/ai-caption-apps-indian-languages,
  checked by them 2026-11-27) — not verified on Submagic's own page.
- Free tier: "free trial lets you upload three short videos" (Hindi page FAQ). No card required (pricing).
- API: yes, public API (https://docs.submagic.co). **MCP: yes, live** — https://api.submagic.co/mcp
  (https://docs.submagic.co/mcp-server; changelog 2026-05-06 https://submagic.canny.io/announcements/submagic-mcp-server-is-live).
- BYOK: not stated.
- Platforms: web + iPhone + Android apps (llms-full.txt lists App Store id6774218784 and Play co.submagic.app).

## 2. CapCut (capcut.com) — auto captions
- Languages: "49 languages for auto-captions and 23 languages for bilingual captions"; Hindi named
  (https://www.capcut.com/tools/hindi-to-english-video-translation-ai). Another CapCut page says "more than 20
  languages" (https://www.capcut.com/resource/generate-subtitles-automatically-for-free, dated 2026-12-14) — CapCut's own
  pages disagree. Other Indic languages: not stated.
- Hinglish/Roman: not stated.
- Translate to English: yes (Hindi source → English target in Auto captions; same page).
- Templates: "All premium templates" on Pro; count not stated (https://www.capcut.com/pricing).
- Editor: full multi-track editor; filler-word removal, keyword highlight (Hindi→English page).
- Pricing: Pro USD 19.99/mo (1,200 AI credits, 1 TB storage); Ultra USD 79/mo; "Displayed pricing is for reference
  only" (https://www.capcut.com/pricing). Free plan USD 0.
- API/MCP: not stated on pages read. BYOK: not stated.
- Platforms: Pro "on mobile, desktop and web" (https://www.capcut.com/tools/prodiscount).
- **India availability (3rd-party, multiple):** blocked in India since 2020; not on Indian App Store/Play; capcut.com
  returned HTTP 451 from India (https://capsai.co/blogs/hinglish-captions-in-capcut, 2026-10-17;
  https://auto-caption.app/guides/capcut-auto-captions, checked 2026-12-26). Not verified by us.

## 3. Captions (captions.ai, API branded Mirage)
- Languages for adding + translating captions (https://captions.ai/help/docs/captions/add-captions, modified
  2026-12-17): ~100 incl. Indic **hi, Hinglish, bn, gu, kn, ml, mr, ne ("Nepalese"), or, pa, sd, ta, te, ur, as** = 14 +
  Hinglish. "Multiple languages" option for mixed speech.
- Hinglish: **yes, listed as a caption language**; script not stated. Dubbing/Lipdub targets include Hindi, Hinglish,
  Tamil (https://captions.ai/help/docs/captions/dubbing, 2026-12-17).
- Translate: yes ("Select No Translation or choose the language you'd like to translate to").
- Duration limits: captions same language 10 min (iOS/desktop), 5 min Android; other language 5 min (same page). Web
  "Captions only" flow: 4–60 s, 9:16 required, 100 MB home uploads (same page).
- Templates: count not stated by vendor; template gallery in API docs
  (https://captions.ai/help/docs/api/video-caption-templates). A community MCP wrapper claims "60+" (3rd-party,
  https://github.com/geopopos/captions-ai-mcp).
- Editor: AI Edit styles, recommended cuts (filler removal), teleprompter, avatars, dubbing, lipdub.
- Pricing (https://www.captions.ai/pricing, "Monthly iOS prices in USD"): Free up to 200 credits (non-renewing),
  **export needs a subscription**; Max $29.99/mo 500 credits 2 seats; Frontier $69.99/mo 1,400 credits; Frontier 2x
  $139.99; 4x $279.99. Extra credits $0.07. Credit cost per minute: not stated on pricing page.
- API: yes — https://api.mirage.app/v1/videos/captions (x-api-key; 50 MB, .mp4/.mov)
  (https://help.mirage.app/api-reference/video-captions/add-captions-to-a-video).
- MCP: only a **documentation-search** MCP (https://captions.ai/help/api-reference/mcp) — does not operate the product.
- BYOK: not stated. Platforms: iOS, Android, web ("Customers on all devices: Desktop, iOS, and Android",
  https://help.captions.ai/docs/captions/add-captions).

## 4. VEED (veed.io)
- Transcription languages (https://support.veed.io/en/articles/6971225-languages-we-support-for-subtitle-generation-and-translation,
  curl-parsed table): Indic with transcription ✅: **hi, ta, te, kn, ml, mr, gu, bn (India & Bangladesh), pa, ur, or,
  as, ne, sd, sa, ks** = 16. Translation-only (no transcription): Konkani, Maithili, Dogri, Bhojpuri, Awadhi.
  "125+ languages" overall (https://www.veed.io/tools/auto-subtitle-generator-online/video-caption-generator).
- Hinglish/Roman: not stated (no "Hinglish" row in the language table).
- Translate: yes; Pro "Translate to 50+ Languages"; translations metered by minute (https://www.veed.io/pricing FAQ).
- Pricing (https://veed.io/pricing/plans.md, EUR, per editor seat): Free €0 (50 AI credits, watermark, **subtitles
  10 min/mo**); Creator €22/mo or €11/mo yearly (unlimited auto subtitles); Pro €47/mo or €23.50/mo yearly. FAQ: "All
  paid plans include unlimited subtitle generation, subject to a fair use limit of 50 hours per month."
- Templates: count not stated. Editor: full browser editor, brand kits, AI avatars, dubbing, eye contact, etc.
- Export: SRT/VTT/TXT on paid (3rd-party summaries; VEED Hindi page says SRT download needs PRO). 
- API: yes (https://api.veed.io; Subtitle API https://www.veed.io/tools/subtitles-api). **MCP: yes but for Fabric
  avatar video generation only** (https://www.veed.io/tools/veed-mcp) — not caption editing.
- BYOK: not stated. Platforms: web; iPhone apps (3rd-party: https://the64th.com/veed-io/).

## 5. Zeemo (zeemo.ai)
- Caption languages (https://zeemo.ai/faq): 95 incl. Indic **hi, ta, ur, bn, kn, ne, mr, sd, gu, sa** = 10. **Telugu,
  Malayalam, Punjabi, Odia, Assamese not in the list.**
- Hinglish/Roman: not stated. Translation: 124+ languages (https://zeemo.ai/tools/video-translator); Hindi listed as a
  translation target (FAQ).
- Pricing (https://www.zeemo.ai/pricing, yearly view): Free US$0 120 credits/yr, 1 min / 200 MB, 720p, 3-day storage;
  Pro US$8/mo 3,600 credits/yr, 3 min / 500 MB, 1080p, 15-day storage; Expert US$13.39/mo 7,200 credits/yr, 5 h / 5 GB,
  4K; Business US$16.07/mo. SRT/ASS + transcript export on paid. "Pro dynamic caption templates", custom font.
  Credits per caption-minute: not stated.
- Templates count: not stated. Editor: caption editor + AI video/image generation studio; batch upload; up to 10 devices.
- API: "API access (Coming soon)" (pricing page). MCP: not stated. BYOK: not stated.
- Platforms: web + iOS + Android (https://zeemo.ai/ai/caption links App Store id1577284115 and Play cn.bluepulse.caption).

## 6. Vrew (vrew.ai)
- Recognition languages: **not stated on official pages read** (https://vrew.ai/en/pricing/). 3rd-party lists:
  Korean, English, Japanese, Spanish, Chinese (https://www.itmedia.co.jp/news/article/2506/26/1250626115/, 2025-06-26).
  No Indic language found. Uses Google Cloud STT / Amazon Transcribe (3rd-party quoting Vrew FAQ,
  https://edit-films.com/vrew-mojiokoshi/). Subtitle translation: "over 100 languages"
  (https://vrew.ai/en/feature/ai-subtitle-translation).
- Hinglish: not stated.
- Pricing (https://vrew.ai/en/pricing/): Free $0 forever, 200 credits/mo = **transcription up to 200 min/mo**
  (watermark — "Watermark-free videos" is a Light feature); Light $118.99/yr (2,000 credits, 2K min, 10 GB);
  Standard $268.99/yr (10K min, 50 GB); Business $295.99/yr.
- Editor: text-based editing, speech editor (regenerates voice), silence remover, AI voice/images/video, Vrew Agent.
- Export: mp4, srt, txt (https://vrew-help.notion.site/Basic-Information-f39ae8491408449c97cbeec9a29bf5ae).
- API/MCP/BYOK: not stated. Platforms: Mac, Windows, Linux desktop + web "Try" editor (pricing page). Mobile apps
  ended 2026-07-01 per notice quoted on AppBrain (3rd-party: https://www.appbrain.com/app/vrew-ai-video-editor-maker/com.voyagerx.vrew.android).

## 7. Kapwing (kapwing.com)
- Auto-caption languages (https://www.kapwing.com/help/add-captions, curl-parsed list, "155 different language
  variants"): Indic **hi-IN, Hinglish (hi-EN), ta-IN, te-IN, kn-IN, ml-IN, mr-IN, gu-IN, bn-IN/BD, pa-Guru-IN, ur-IN/PK,
  or, as, ne-NP, sa** = 15 + Hinglish. Sindhi not found.
- Hinglish: **yes, as a recognition language variant "Hinglish (Hindi and English) (hi-EN)"**; output script not stated.
- Translate: "over 60 languages" (pricing) / "100+ languages" (https://www.kapwing.com/subtitles/translator).
- Pricing (https://www.kapwing.com/pricing): Free 10 credits — auto-subtitling up to 10 min, watermark, 720p, 4-min
  exports, 5 GB; **Pro $16/mo, auto-subtitling up to 1,000 min/mo**, translate 500 min, 4K, 6 GB uploads, 2-h exports,
  200 GB storage, custom fonts, brand kit; Business $50/mo 4,000 min, 800 GB. Annual saves 33%.
- Editor: full multi-track browser editor, transitions, chroma key, Smart Cut (silence removal), stabilisation,
  background removal, real-time collaboration, version history.
- Export: MP4, PNG, JPG, MP3, GIF; SRT/VTT; transcript.
- **MCP: yes, live for all users** — https://www.kapwing.com/mcp (https://www.kapwing.com/help/about-the-kapwing-mcp,
  updated 2026-12-23; v1.0 2026-10-12 per https://www.kapwing.com/help/release-notes-kapwing-mcp). Uses existing
  account credits ("no extra billing"). Public developer API: not stated on pages read.
- BYOK: not stated. Platforms: web.

## 8. SubtitleBee (subtitlebee.com)
- Languages: "more than 120 languages" (https://subtitlebee.com/); Hindi listed among translation languages
  (https://subtitlebee.com/translate-subtitles-multiple-languages). Other Indic languages: not stated on pages read.
- Hinglish/Roman: not stated.
- Pricing (https://subtitlebee.com/pricing): Free 10 min video, 1 export; Starter $19/mo ($16.6 yearly) 240 min, 12
  videos, 20 min/video, 15 fonts; Premium $49/mo 1,050 min; Business $129/mo 3,600 min. Exports MP4/AVI/MOV; free
  trial downloads disabled.
- Templates: "font styles" 5/15/30/All; caption template count not stated. Editor: subtitle editor, crop/resize,
  progress bar, overlay captions — no multi-track editor stated.
- API/MCP/BYOK: not stated. Platforms: web.

## 9. Simplified (simplified.com)
- Subtitle generator page: "Translate to 30+ languages", export .srt/.txt or video; "Free to start. Included in every
  Simplified plan." (https://simplified.com/subtitle-generator). Indic languages: Hindi shown as a UI chip ("हि");
  list not stated.
- Pricing: Pro "$19 per month" billed annually (https://simplified.com/pricing); caption minutes not stated.
- Hinglish, templates count, API/MCP, BYOK: not stated. Positioned as a marketing-agent suite, not a caption tool.

---------------------------------------------------------------------------------------------------------------------

## 10. Indian-focused / Hinglish tools found

### 10a. AutoCap (autocap.in)
- Indic: 12 incl. English — hi, bn, gu, kn, ml, mr, or, pa, ta, te, ur (+en) (https://www.autocap.in/; list per
  https://reeltopus.com/best/ai-caption-apps-indian-languages, 3rd-party). Roman/Hinglish: yes ("Roman letters, in the
  language's own script, or translated to English", https://www.autocap.in/).
- Pricing (https://www.autocap.in/pricing, INR, GST not stated): Free 2 min/mo, 60 s/video, watermark, 32 styles;
  Starter ₹399/90 min; Editor ₹699/180 min (full editor: text, elements, sounds, media); Studio ₹999/300 min (65
  Dynamic templates); Pro ₹1,499/480 min. **97 caption styles** total; export up to 2K; SRT & VTT; 5-min max video;
  watermark removal ₹99 one-time. Browser rendering; audio sent to "transcription provider".
- API/MCP/BYOK: not stated. Platform: web.

### 10b. CapEase (capease.in)
- Indic (https://capease.in/): hi, bn, mr, ta, te, kn, ml, gu, pa, or (10 scripts) native or Romanized (Hinglish,
  Tanglish, Telugish, Kanglish, Manglish…); translation into 32 languages.
- **94 caption styles; 88 fonts "with faces for every Indian script"**; 25+ word/letter animations; Auto Trim (pauses,
  fillers incl. "matlab", retakes; every cut listed, one-tap restore); speaker detection & per-speaker colours;
  behind-person styles; split/delete, zoom/move/rotate/crop, logos; Reels safe-zone; brand presets (Studio).
- Upload MP4/MOV/WEBM/MP3/WAV up to 2 GB and 10 min. Export 1080p MP4, SRT, VTT.
- Pricing (INR): Free 3 min/mo, 1 GB, watermark, 720p; Creator ₹299/120 min, 10 GB; Pro ₹699/400 min, 50 GB; Studio
  ₹1,999/1,500 min, 200 GB. TRY ₹12/video for 1080p no watermark. GST: not stated.
- API/MCP/BYOK: not stated. Platform: web.

### 10c. Captik (captik.in)
- Indic: hi, bn, gu, kn, ml, mr, or, pa, ta, te + en; Hinglish in Roman; native script or translated to English
  (https://captik.in/ FAQ).
- **100 caption templates; 1,150 motion graphics** (UPI, salary slip, EMI, property cards filled from spoken numbers);
  37 AI Edit styles; "Words behind you"; camera tracking; 420 sounds; keyframes; custom fonts; clips from long videos (up
  to 3 h, 60 min free/mo); export MP4 9:16/16:9/1:1/4:5 1080p or 4K, SRT on every plan.
- Platforms: web, **Android app**, iPhone app "with Apple for review", **plugins for Premiere Pro, After Effects,
  DaVinci Resolve**. Renders on its servers.
- Pricing (INR **+18% GST**): Free 2 caption min, watermark; Starter ₹349/69 min; Editor ₹699/140 min; Pro ₹1,499/310
  min; week ₹99/18 min; ₹20 to unwatermark one video. One-time 30-day passes or UPI Autopay.
- Claims "2.5L+ users", "4,700+ creators have paid" (their claim).
- API/MCP/BYOK: not stated.

### 10d. DesiCaptions (desicaptions.com)
- Indic: hi, mr, bn, te, ta, gu, kn, ml, pa, or, ur (11), each Roman or native; English translation
  (https://www.desicaptions.com/).
- 32 caption templates; burn-in or SRT/VTT/ASS; upload up to 4 GB, 5 min (15 min Agency); Premiere Pro extension.
- Pricing: 2 free min; Creator ₹299 ($6)/120 min; Agency ₹1,499 ($24)/600 min; top-up 100 min ₹349. No watermark on
  paid. API/MCP/BYOK: not stated. Platform: web + Premiere extension.

### 10e. Captixa (captixa.com) — closest match to our BYOK/local story
- Desktop app, Windows 10/11 + macOS (https://captixa.com/). Transcription via **Groq, OpenAI, Deepgram (user's own key)
  or local Whisper (offline, 75 MB–3 GB models)**; translation/Roman via Groq, OpenAI or Gemini with own key; "API keys
  stored on your computer only". Video never uploaded.
- 100 languages incl. 14 South Asian: hi, ur, bn, ta, te, ml, kn, gu, mr, pa, ne, si, sd, ps. **Hindi→Hinglish and
  Urdu→Roman Urdu word by word, timings kept.**
- **128 caption presets**, 77 highlight + 34 entry animations, 98 fonts + custom .ttf/.otf; jump cuts (silence/filler),
  DeepFilterNet voice cleanup, -14 LUFS, batch captions, reframe, swear censor.
- Export MP4 up to 4K, transparent ProRes 4444 / WebM / PNG sequence, SRT, VTT, ASS, transcript.
- Pricing (USD): Free — 5 videos/day up to 2 min each, all presets, watermark, personal use; Pro $9.99/30 days, $59/yr,
  **$99 lifetime**, $4.99 7-day, Agency 5 computers $199 once.
- API/MCP: not stated. Mobile: none.

### 10f. Others seen in search (not deep-checked; excerpts only, treat as unverified)
- Shabd (shabd.io): Hinglish, "100+ caption templates", "100 languages", video rendered on device, Premiere/AE plugin.
- Reeltopus: "22 Indian languages", Hinglish, long→shorts, from $9.99/mo (its own page, read 2026-12-27).
- Bol Studio (bolstudio.in): "120+ caption templates", 14 speech languages, transparent export.
- Desi Subtitles, Bolo Captions, Headroom (web/Android/iOS, 4.5 on Play), CaptionOS, benaam.cc, CapGen, Captionit ("150
  animated looks"), Lafz (offline on M-series Mac, Indian languages) — all advertise Hinglish/Roman captions.
- Takeaway: Hinglish Roman captioning is a crowded Indian niche with ≥15 live products as of 2026-12-27.

---------------------------------------------------------------------------------------------------------------------

## 11. Derived numbers (our arithmetic, from prices above)
INR per caption-minute, top monthly tier shown (GST: Captik excl.; AutoCap/CapEase/DesiCaptions not stated; Vaakya incl.):
| tool | entry paid | ₹/min entry | best tier | ₹/min best |
|---|---|---|---|---|
| Vaakya (📐 priced, billing not live) | Creator ₹249/150 | 1.66 | Studio ₹899/1,200 | 0.75 |
| CapEase | Creator ₹299/120 | 2.49 | Studio ₹1,999/1,500 | 1.33 |
| DesiCaptions | Creator ₹299/120 | 2.49 | Agency ₹1,499/600 | 2.50 |
| AutoCap | Starter ₹399/90 | 4.43 | Pro ₹1,499/480 | 3.12 |
| Captik (+18% GST) | Starter ₹349/69 | 5.06 | Pro ₹1,499/310 | 4.84 |
| FluxoCut | Editor ₹299/90 | 3.32 | Editor Max ₹969/600 | 1.62 |
USD tools by minutes: Kapwing Pro $16 → 1,000 auto-subtitle min ($0.016/min); VEED Creator €11–22 → unlimited (50 h
fair use); SubtitleBee $19 → 240 min ($0.079/min); Vrew Light $118.99/yr → 2,000 min/mo. No FX conversion done.
