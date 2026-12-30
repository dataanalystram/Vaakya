# Clean-room record — Vaakya vs FluxoCut

Rule: FluxoCut is studied **only** through what any member of the public can see. No installers,
plugins, app JS bundles, network/API traffic, decompilation, or code reuse. None of their text,
style/template names, layouts, logos or branding are copied into Vaakya.

## 1. Public marketing / legal pages read (web_fetch / curl of HTML text, 2026-12-23 ~02:15–02:20 GMT)
| URL | What was used |
|---|---|
| https://fluxocut.com/ | feature claims (languages, fonts, styles count, Auto Trim, plugins, FAQ) |
| https://fluxocut.com/pricing | plans, prices, allowances |
| https://fluxocut.com/plugins | plugin capabilities & host versions (page text only; download links NOT followed; listed SHA-256 values not used) |
| https://fluxocut.com/changelog | dated feature history |
| https://fluxocut.com/privacy | data flows (third-party ASR + LLM for transliteration/translation, R2 + EU render server, Razorpay/Dodo) |
| https://fluxocut.com/terms | metering rules, credit/forfeit rules, device limits |
| https://fluxocut.com/sitemap.xml, /robots.txt | page discovery; robots `Disallow: /app /api /plugin …` respected (not crawled) |

Tried and **404** (no public style gallery reachable by fetch): /styles, /templates, /gallery, /faq, /refund, /blog.

## 2. Logged-in UI observation (source: `reports/FLUXOCUT_APP_OBSERVATION.md`, 2026-12-23)
Source line for every E7/E8 claim: **normal-user UI observation, 2026-12-23, email sign-in (6-digit code),
no devtools, no network inspection, no bundle access.** Performed by a separate browser task on the free plan.
The Google sign-in button was not used. One stale session was removed through the product's own "Device limit"
dialog to get in (a normal user action). It recorded visible UI, labels, flows and the captions FluxoCut
produced for our own test clip `benchmark_inputs/hindi_test_clip.mp4`. Used only as behavioural
evidence for the feature map. The template names it lists are **recorded for evidence only and must not
be reused**; Vaakya styles will be original designs with original names (Stage B).

### 2.1 What we may and may not take from the observation
- **May use:** that a capability exists (e.g. per-word styling, caption delay, safe-zone overlay), counts
  (82 languages, 65 styles, 1,942 fonts), plan gates, and the caption text FluxoCut produced for our own clip.
- **May not use:** their template/style names (Lyrical Pop, Ekdam, Zyada, Karaoke-as-named, Hormozi, … — the
  full list in the observation file is evidence only), their default colours (#22c55e highlight, #0b0b0d
  background), their screen layout (left-rail tab order, right-dock panel arrangement, 2-step new-project
  dialog wording), onboarding/tour copy, UI labels as wording (e.g. "Intelligent captions", "Fill gaps",
  "Viral blend"), their logo, name or marketing copy. Stage B designs its own information architecture,
  naming and visual language, and the design review checks against this list.
- Our product name is a single renameable constant (`PRODUCT_NAME` in `engine/crates/vaakya-core/src/config.rs`
  and `web/src/lib/product.ts`); nothing in Vaakya references FluxoCut by name outside `reports/`.

## 3. Not done (by design)
- Plugin installers (`/api/plugin/download?...`), `install-mac.sh`, any `.zxp/.zip/.exe` — **not downloaded**.
- `/app` JS bundles, source maps, WASM, API endpoints — **not fetched/inspected**.
- No automated scraping of the logged-in app; no reverse engineering.

## 4. REA usage
REA (https://github.com/morluto/rea, MIT, cloned to /tmp/rea at commit 010226079946c3b147d4e9cb1feb7d768fc2917c)
was read for its **method** (evidence records with provenance → observation vs inference vs unknown → obligation
ledger). The method was applied by hand to the public evidence above. REA tooling was **not run against any
FluxoCut artifact** (none were obtained). REA may later be run on Vaakya's own builds.

## 5. Independence of Vaakya implementation
All Vaakya code was written in this project: Rust engine (`engine/`), Payload app (`web/`). Transliteration
tables were derived from the Unicode Brahmic block layout and written by hand (no third-party data table
bundled); the colloquial rules and lexicon are our own. Third-party components are open-source libraries
(whisper.cpp [MIT] via whisper-rs [Unlicense], axum/tokio/serde [MIT/Apache], hound [Apache-2.0], Payload [MIT]) and
OpenAI Whisper ggml weights [MIT]. ffmpeg/espeak-ng are invoked as external CLIs (espeak-ng only for
offline test-data generation, not shipped).
