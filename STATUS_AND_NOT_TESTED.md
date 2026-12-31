# Vaakya: status, what's left, and what's NOT TESTED
Snapshot date: 2026-12-30 (sandbox, Europe/Dublin). Nothing here is fabricated. "NOT TESTED" means no run exists.

## Update 2026-12-31 (branch build/all)
Verified by runs:
- GitHub CI on 0677561: engine (fmt, core/providers/mcp/render tests incl. timeline, behind-speaker e2e with MODNet), web (tsc + int incl. tiers, fonts, premium, device-key), plugins (mock hosts): all green with ffmpeg 8.1.
- Demo clips rendered by the engine in CI (`demos` workflow): 10 styles + captions behind the speaker; in README and docs/demos. Hand-written word timings on a CC0 still photo, no speech.
- Fixed: highlighted (scaled) word overlapped its neighbours; VFR phone video not detected on older ffprobe; blank ffmpeg error messages.
Known limits:
- ffmpeg 6.1 (Ubuntu 24.04 package) crashes on the multitrack timeline export. The engine needs ffmpeg 7+, warns at start-up and reports it in /health; the engine image (engine/Dockerfile) ships ffmpeg 8.1.
NOT TESTED / not built (still):
- Real speech end to end in CI (upload -> TinyASR -> captions -> render) on Telugu/Hindi clips.
- English subtitles from Indian speech (IndicTrans2 downloaded, not wired).
- Playwright run through every screen and button per plan; re-time button in the editor; music panel click-through.
- Plugins inside real Premiere/After Effects/Resolve; brand-font upload clicked in a browser; live ElevenLabs/BYOK; Android on-device ASR.
- Engine image: built in CI, not deployed anywhere.

## 1. Done and verified (latest runs)
- Web app (Next.js + Payload 3): `tsc` clean; `next build` exit 0 (logs/ui_build2.log, 2026-12-27).
- Integration tests: 52/52 pass (auth 16, app 10, routing 5, export-trim 2, site 19). Logs: logs/ui_int3.log, ui_int4.log, ui_site_int3.log.
- Engine (Rust) gates on 2026-12-27: fmt + clippy `-D warnings` clean; providers 11+16, core 40, mcp 9+18, asr 26, server 3+9+7, render 5+4+11+4 tests passing.
- Caption style presets: 134 originals, 15 groups, 95 font families (fonts/manifest.json = 199-family launch set).
- ASR (FLEURS read speech, real audio): 13 Indic languages, test WER 0.112 (greedy) / 0.107 (beam + LM, LM off by default). Hindi Roman captions: native ASR + transliterator, Roman WER 0.082 on 12 clips (Apex Hinglish model 0.310, opt-in only). World languages: Whisper turbo average WER 0.079 across 13 languages (5 clips each). See reports/ASR_INDIC_SUMMARY.md, reports/ASR_QUALITY.md.
- Pricing / storage / BYOK caps: deploy/plan_limits.json, reports/COST_AND_PRICING.md (lowest worst-case margin 10.6%).
- Cloudflare config: deploy/wrangler.toml, deploy/.env.example, docs/DEPLOY_CLOUDFLARE.md. D1 `vaakya-db` and Turnstile exist in your account.
- Competitor research (public pages, 2026-12-27): research/COMPETITORS.md and reports/WHY_VAAKYA_WINS.md §6.

## 2. Built but NOT verified (needs a re-run)
- `vaakya-core`: new English-loanword module (translit/loanwords.rs, keeps "video", "bus" etc. in English spelling inside Roman Telugu/Hindi/Tamil captions). 8 compile errors fixed on 2026-12-30, but the sandbox lost its C linker, so the tests have NOT been re-run. Spellings not checked by a native speaker.
- Engine remote media (`media_url` / presigned `upload_url`, SSRF guard): vaakya-server/src/remote.rs, tests/remote.rs, docs/ENGINE_REMOTE_MEDIA.md. Builds (logs/remote_build1.log); tests never ran because of the core compile error.
- Tauri 2 apps (apps/tauri, docs/APPS.md): Linux `cargo check` failed only because of the same core error; re-run needed.
- Mobile UI fixes (single-column editor, header): build passes, but mobile screenshots are from BEFORE the fix. The old mobile shots show the editor preview cut off and a crowded dashboard header.
- Payload Critical-CH header fix + lazy analytics (site speed): in the source, not measured.
- Editor plugins (apps/plugins, 2026-12-31): Premiere Pro UXP panel, After Effects ScriptUI script, DaVinci Resolve Python script, all signing in with the existing Settings > API keys. Unit tests plus mock-host tests (node --test, python -m unittest) pass in the sandbox and run in CI job `plugins`. None has been run inside Premiere, After Effects or Resolve.

## 3. Not built yet
- Telugu/Hindi/other speech → English subtitles: built-in Whisper "translate" path exists but quality is NOT measured. IndicTrans2 offline translator (MIT, int8 ONNX) downloaded to models/indictrans2/, not wired into the engine. No "Subtitles in English" option in the app UI yet (app offers native / Roman / both). Eval set ready: 105 FLEURS clips, 7 languages (reports/data/fleurs_st/).
- Web app sending `media_url`/`upload_url` to the engine (cloud uploads via R2).
- Payload D1 migrations; removing `sharp` (LGPL, doesn't run on Workers).
- Simplified-Chinese output for zh-Hans (base/small Whisper write Traditional).
- Every-button click crawler across all app screens; security scan.
- Cloudflare deployment: NOT deployed. Site screenshots: none current (folder empty).
- Things competitors already have that we don't: shipping mobile apps, NLE plugins, a polished editor with behind-subject captions and tracking, larger free tiers (Vrew 200 min/month).

## 4. NOT TESTED (full list)
- Real Hinglish/Teluglish creator audio (only formal FLEURS read speech tested); 9 of 22 official Indic languages; language auto-detect.
- Translation quality (any language → English).
- Long-audio chunking; punctuation accuracy; GPU; IndicConformer on a phone.
- Real provider APIs for bring-your-own-key (OpenAI, Groq, Gemini, Deepgram, AssemblyAI, ElevenLabs, Sarvam, Ollama, LM Studio): mock HTTP only; some model names/payloads unverified. No paid API calls were made.
- Real Claude/other MCP clients against our MCP server.
- Real Google sign-in (local mock only); real email (OTP, reset); real payments, App Store / Play receipts.
- R2 storage (not enabled: needs your card in the Cloudflare dashboard); resumable multi-GB uploads against real R2.
- Cloudflare Workers/OpenNext build and deploy; D1 in production.
- Trimmed-video export through the real engine; `/v1/text` Roman export with a real provider.
- iOS, Android, macOS and Windows app builds.
- `/sign-in` hydration warning (unconfirmed); smoke test since the latest edits; Lighthouse after the speed fix.
- Tamil, Santali and Japanese text in screenshots shows boxes (sandbox lacks fonts), not checked on a real device.
- Editor plugins inside the real apps: Premiere (SRT import, then the manual drag to a caption track; sequence audio export with an .epr preset), After Effects (text layers with Indic fonts; curl on Windows), Resolve (ImportMedia/AppendToTimeline with .srt; Studio 21.1+ required for Python). Free-plan keys are read-only, so plugin export is refused on Free.

## 5. Things you need to do / decide
1. Enable R2 in the Cloudflare dashboard (needs a card).
2. Replace the saved Cloudflare Global API Key with a scoped API token (the global key has full account access).
3. Licence: web/package.json says MIT (from the Payload template), engine says UNLICENSED. Pick one.
4. Legal pages (terms, refunds, privacy) need a lawyer; testimonials on the site are placeholders.
5. Engine needs a server outside Workers (VPS, Fly, or Cloudflare Containers); see docs/DEPLOY_CLOUDFLARE.md.
6. Real test audio: a few minutes of your own Telugu/Hinglish videos with correct captions would let us measure real accuracy.

## 6. Running it locally
See docs/DEPLOY_CLOUDFLARE.md and deploy/.env.example. Models (~2.6 GB) are NOT in this zip; see docs/THIRD_PARTY.md for sources.
