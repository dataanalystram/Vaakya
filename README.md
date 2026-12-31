# Vaakya

**Word-timed captions for Indian creators: Telugu, Hindi and 13 more Indian languages, in native script or the way people actually type (Telugish, Hinglish, Tanglish), plus Auto Trim, music, and captions that pass behind you.**

Vaakya is a web app, an Android app (in progress) and a desktop app built on one Rust engine. It runs its own speech models, so a caption minute costs us almost nothing. That is why it's cheaper than the alternatives.

> Status: pre-release (December 2026). Not deployed yet. Every claim below links to the run that proves it; anything without a run is marked **not tested**. Full list: [STATUS_AND_NOT_TESTED.md](STATUS_AND_NOT_TESTED.md).

![Editor with Hindi captions](docs/images/editor-captions.png)

## What it does

| | |
|---|---|
| **Captions in 15 Indian languages** | Native script or Roman (Telugish/Hinglish). Built-in TinyASR engine, word-level timing. Speech accuracy measured on 13 of them. |
| **English words stay English** | "video", "bus", "office" are kept in English spelling inside Roman captions. English recall in Roman Telugu captions 0.40 → 0.72, Hindi 0.39 → 0.67 on 1,200 held-out clips ([report](reports/CODEMIX_EVAL.md)). |
| **Captions behind you** | A person matte (MODNet) puts the words behind the speaker. Tested on 6/6 real photos ([proof](reports/behind_speaker/)). |
| **Auto Trim** | Cuts silences and fillers; one shared minute allowance with captions. |
| **172 caption styles, 1,956 fonts** | Anime, funny, kids, world and premium groups; shine, stair and scatter animations; move captions, change colours. 199 fonts ship with the app; the rest of Google Fonts downloads on first use. |
| **Music with auto-ducking** | Five licensed tracks included; music dips under speech automatically. |
| **Use your own AI key** | Bring an ElevenLabs, OpenAI, Sarvam or other key. Your ElevenLabs key can stay in your browser and never reach our servers. |
| **Best accuracy (optional)** | ElevenLabs Scribe on Vaakya's key, at 2× minutes. Ready to switch on. |
| **Multi-track editor** | Video, audio, music, text and caption lanes; transitions, keyframes, filters; MP4, MOV, WebM and audio-only exports. |
| **Editor plugins** | Pull Vaakya captions into Premiere Pro (caption file into the bin; send sequence audio), After Effects (one text layer per caption) and DaVinci Resolve (SRT into the Media Pool) with an API key. Unit and mock-host tests only; **not tested inside the apps** ([apps/plugins](apps/plugins/README.md)). |

<table>
<tr>
<td><img src="docs/images/behind-off.jpg" alt="Captions in front" width="360"></td>
<td><img src="docs/images/behind-on.jpg" alt="Captions behind the speaker" width="360"></td>
</tr>
<tr><td align="center">Captions in front</td><td align="center">Captions behind the speaker</td></tr>
</table>

## Working demos

Rendered by the real engine (`vaakya-render`) in CI, not mock-ups: the `demos` workflow runs
`cargo run --release -p vaakya-render --features matte --example demo_reel` and uploads the clips.
Each is 720x1280 at 30 fps; full-quality MP4s are in [`docs/demos/`](docs/demos/). The source is a CC0
portrait with a slow push-in and word timings written by hand, so these show styles and fonts, not speech recognition.

<table>
<tr><td align="center"><img src="docs/demos/golden-hook.gif" width="170" alt="Golden Hook"><br><sub><b>Golden Hook</b><br>Telugish</sub></td><td align="center"><img src="docs/demos/pill-chase.gif" width="170" alt="Pill Chase"><br><sub><b>Pill Chase</b><br>Hinglish</sub></td><td align="center"><img src="docs/demos/shine-line.gif" width="170" alt="Shine Line"><br><sub><b>Shine Line</b><br>Telugish</sub></td><td align="center"><img src="docs/demos/shonen-shout.gif" width="170" alt="Shonen Shout (Anime)"><br><sub><b>Shonen Shout (Anime)</b><br>Hinglish</sub></td></tr>
<tr><td align="center"><img src="docs/demos/kawaii-pop.gif" width="170" alt="Kawaii Pop (Kids)"><br><sub><b>Kawaii Pop (Kids)</b><br>Telugish</sub></td><td align="center"><img src="docs/demos/crayon-box.gif" width="170" alt="Crayon Box (Kids)"><br><sub><b>Crayon Box (Kids)</b><br>Hinglish</sub></td><td align="center"><img src="docs/demos/filmi-dhamaka.gif" width="170" alt="Filmi Dhamaka"><br><sub><b>Filmi Dhamaka</b><br>Hindi</sub></td><td align="center"><img src="docs/demos/stair-step.gif" width="170" alt="Stair Step"><br><sub><b>Stair Step</b><br>Telugish</sub></td></tr>
<tr><td align="center"><img src="docs/demos/telugu-native.gif" width="170" alt="Golden Hook"><br><sub><b>Golden Hook</b><br>Telugu script</sub></td><td align="center"><img src="docs/demos/mega-word.gif" width="170" alt="Mega Word"><br><sub><b>Mega Word</b><br>Hinglish</sub></td><td align="center"><img src="docs/demos/behind-you.gif" width="170" alt="Captions behind you"><br><sub><b>Captions behind you</b><br>MODNet matte</sub></td></tr>
</table>

## Screenshots

| Home | Styles |
|---|---|
| ![Home](docs/images/dashboard.png) | ![Styles](docs/images/editor-styles.png) |
| **Auto Trim** | **Music** |
| ![Auto Trim](docs/images/editor-trim.png) | ![Music](docs/images/editor-music.png) |
| **Language & AI** | **Plans** |
| ![Language and AI](docs/images/language-ai.png) | ![Plans](docs/images/plans.png) |

<img src="docs/images/mobile-editor.png" alt="Mobile editor" width="300">

## Pricing (planned, INR)

| Plan | Price | Minutes |
|---|---|---|
| Free | ₹0 | 10 min a month, no watermark |
| Starter | ₹15 once | 20 min, 7 days |
| Week Pass | ₹59 once | 45 min, 7 days |
| Creator | ₹249 / month | 150 min |
| Pro | ₹449 / month | 420 min |
| Studio | ₹899 / month | 1,200 min |
| Top-up | ₹49 | +120 min, never expire |
| Storage add-on | ₹349 | +100 GB |

Web prices, GST included; app-store prices are higher (store fees). Minutes cover captions and Auto Trim together; new jobs stop when minutes run out. Best accuracy (ElevenLabs Scribe) uses 2 minutes per audio minute. Own AI keys don't use minutes, up to each plan's fair-use limit.

Source of truth: [`deploy/plan_limits.json`](deploy/plan_limits.json). Competitor comparison (12 tools, vendor pages read 30 Dec 2026): [research/COMPETITORS_INDIA_2026-12-30.md](research/COMPETITORS_INDIA_2026-12-30.md).

## How it's built

```
engine/        Rust workspace: core (captions, transliteration), asr (TinyASR, Whisper, IndicConformer),
               render (ffmpeg pipeline, styles, behind-speaker), matte, providers (BYOK), server (HTTP API), mcp
web/           Next.js 15 + Payload 3: site, editor, accounts, plans, billing (Razorpay/Stripe test mode)
apps/tauri/    Tauri 2 shell: desktop (on-device export), Android (CI build), iOS (later)
deploy/        Cloudflare Workers + D1 + R2 config, plan limits
docs/          Architecture, deploy, apps, MCP, third-party licences, plans
reports/       Benchmarks and test proof
```

More: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [docs/APPS.md](docs/APPS.md) · [docs/DEPLOY_CLOUDFLARE.md](docs/DEPLOY_CLOUDFLARE.md) · [docs/MCP.md](docs/MCP.md)

## Run it locally

```bash
# engine (TinyASR + behind-speaker)
cd engine
cargo build --release -p vaakya-server --no-default-features --features tinyasr,matte
VAAKYA_ASR=tiny ./target/release/vaakya-server

# web
cd web
pnpm install
cp .env.example .env   # then set PAYLOAD_SECRET, DATABASE_URL, VAAKYA_ENGINE_URL, VAAKYA_ENGINE_TOKEN
pnpm dev
```

Optional: `VAAKYA_PREMIUM_ELEVENLABS_KEY` switches on Best accuracy. Models download with `scripts/fetch_modnet.sh` and `scripts/bench_tinyasr.sh` (TinyASR); they are never committed.

## Tests

```bash
cd engine && cargo test --workspace            # core, providers, render, mcp, asr
cd web && pnpm exec vitest run tests/int       # accounts, tiers, devices, minutes, BYOK, premium, export, trim
```

Latest results are recorded in `reports/` and the open draft pull requests. **Not tested yet:** the full Playwright run through every screen, the Android app on a device, iOS, a live ElevenLabs key, cloud deployment.

## Third-party models and data

TinyASR (Apache-2.0, trained on YODAS v3, CC BY 3.0), MODNet, IndicVoices (CC BY 4.0) and others. Attribution and licences: [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md).

## Licence

Not decided yet (MIT or proprietary). Until a licence file is added, all rights are reserved.
