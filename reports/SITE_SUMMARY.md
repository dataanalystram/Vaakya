# Marketing site — summary (capt-site-seo)

Written 2026-12-27 from the files on disk. Every number below is copied from a log or Lighthouse JSON named next to it;
nothing was re-measured for this summary (no build or server was run on 2026-12-27).

## Status in one paragraph
Payload-backed marketing site (Next.js App Router, route group `web/src/app/(site)`), 48 public pages crawled, int tests
19/19 pass. E2E: run 1 (build 1) 26/26 pass; run 2 (build 2) 12 passed / 2 failed / 12 skipped — the 2 failures are the
`/plans` redirect assertion in a **stale copy of the spec** in the build folder (the workspace spec already tests `/byok`),
and the 12 skips are the serial tests after it, including screenshots. Lighthouse home mobile (run 1) 47 / 96 / 100 / 100.
Two perf changes made on 2026-12-27 (Critical-CH limited to /admin; Cloudflare beacon lazyOnload) are **not built or
measured yet**.

## Pages (48, from the run-2 crawl: `reports/data/site-links-desktop.json`, 0 problems, every internal link 200)
- Core: `/`, `/hi` (Hindi home), `/features`, `/pricing`, `/use-your-own-ai`, `/languages`, `/blog`, `/changelog`
- Provider guides (10): `/use-your-own-ai/{groq, google-gemini, deepgram, elevenlabs, assemblyai, sarvam, openai, ollama, lm-studio, vaakya-desktop}`
- Language pages (21): see Languages below
- Blog: 2 posts (`/blog/how-we-measure-caption-accuracy`, `/blog/hinglish-tanglish-roman-script`), 3 categories (`engineering`, `languages`, `product`)
- Legal (4 drafts): `/legal/{privacy, terms, refunds, cookies}`
- Also served: `/sitemap.xml`, `/robots.txt`, 404 page, `/preview` + `/exit-preview` (draft mode), CMS redirects (`/plans`→`/pricing`, `/byok`→`/use-your-own-ai`, both 308)

## CMS model
Collections: Pages, Posts (+ Categories, Authors), Changelog, LegalPages, LanguagePages, AiProviders, Redirects, SiteMedia, SiteEvents.
Globals: site-header, site-footer, site-settings, seo-defaults, announcement-bar. Admin view `/site-analytics`.

Blocks (14, `web/src/collections/site/blocks/index.ts`): hero, featureGrid, steps, comparisonTable, testimonials, faq, cta,
pricingTable, languageShowcase, styleGallery, metricsStrip, richText, mediaBlock, providerDirectory.

## Languages
- Site locales: English live (`en-IN`), Hindi home (`/hi`) with hreflang en ↔ hi (e2e-tested). Others defined as "ready" in `locales.ts`, no content.
- Language landing pages (21): Indian 16 — hindi, tamil, telugu, bengali, malayalam, punjabi, assamese, gujarati, kannada,
  marathi, nepali, odia, sanskrit, urdu, hinglish-subtitles, tanglish-subtitles; World 5 — spanish, arabic (RTL), portuguese,
  french, indonesian. World pages say accuracy is "not measured yet" (see "World-language wording" below).

## Tests
| suite | result | source |
|---|---|---|
| Integration (vitest) | **19/19 passed** (137.99 s) | `logs/site_int.log` |
| E2E run 1, build 1, desktop + mobile | **26/26 passed** (6.8 min) | `logs/site_e2e_run1.log` |
| E2E run 2, build 2, desktop + mobile | **12 passed, 2 failed, 12 skipped** (4.2 min, EXIT=1) | `logs/site_e2e.log`, `reports/data/site-e2e.json` |

Run 2 detail: passed on both viewports — crawl (48 pages, 0 problems), sitemap/robots, hreflang, every button, home CTAs,
first-party analytics (+GPC). Failed on both: `redirects, 404 and preview guard` — expected 308 on `/plans`, got 200,
because the app agent's `(app)/plans/page.tsx` now owns `/plans`. The build copy (`/workspace/.cache/vsite`) had an old
spec; the workspace spec (`web/tests/site/e2e/site.e2e.spec.ts`) already uses `/byok` → `/use-your-own-ai`, but that version has
**not been run**. Skipped (serial after the failure): pricing, use-your-own-ai (R14), "Switch AI per language", world-language
pages/RTL, reduced motion, screenshots. These passed in run 1 against build 1.

## Lighthouse (localhost:3100, `next start`, shared 2-vCPU aarch64 box, load avg ~8 during run 1)
Scores are performance / accessibility / best-practices / SEO.

| page | form factor | run | perf | a11y | bp | seo | source |
|---|---|---|---|---|---|---|---|
| / | mobile | r1 (build 1) | **47** | **96** | **100** | **100** | `r1-summary.txt`, `r1-home-mobile.json` |
| / | mobile | r2 (build 2) | — not measured: Chrome failed to start ("waiting for dynamic debugging port"), no JSON written | | | | `r2.log` |
| / | desktop | r2 | 53 | 100 | 100 | 100 | `r2-summary.txt` |
| /pricing | mobile | r2 | 82 | 96 | 100 | 100 | `r2-summary.txt` |
| /pricing | desktop | r2 | 97 | 96 | 100 | 100 | `r2-summary.txt` |
| /use-your-own-ai | mobile | r2 | 75 | 100 | 100 | 100 | `r2-summary.txt` |
| /use-your-own-ai | desktop | r2 | 93 | 100 | 100 | 100 | `r2-summary.txt` |
| /hi | mobile | r2 | 52 | 100 | 100 | 100 | `r2-summary.txt` |
| /hi | desktop | r2 | 91 | 100 | 100 | 100 | `r2-summary.txt` |

All files in `reports/data/lighthouse_site/`. Home mobile r1 metrics: FCP 2.7 s, LCP 4.7 s (element `p.hero__sub`), TBT 5,260 ms,
CLS 0, Speed Index 4.2 s; "redirects" 630 ms (Payload's Critical-CH restart); render-blocking CSS 530 ms; 584 KiB total.
Main thread: script evaluation 4.4 s, style & layout 3.3 s; the heaviest scripts are Next/React framework chunks.
r2 still includes the Critical-CH restart (630 ms on /hi mobile, 210 ms on / desktop) — build 2 did not contain the fix.
The low mobile perf is dominated by TBT on a loaded 2-core host; expect better numbers on an idle machine or Cloudflare, but that is not measured.

## Perf changes on 2026-12-27 (not built, not measured)
1. `web/next.config.ts`: the header rule Payload's `withPayload` adds to `/:path*` (Accept-CH, Vary, Critical-CH for
   `Sec-CH-Prefers-Color-Scheme`, plus X-Powered-By) is re-scoped to `/admin/:path*`. Only rules containing `Critical-CH` are touched.
   Expected effect: removes the ~630 ms (mobile) / ~210 ms (desktop) request restart on every public page. Checked: tsc on the
   file passes; the transformed rule list was printed from the real `withPayload` output (one rule, source `/admin/:path*`).
2. `web/src/app/(site)/layout.tsx`: Cloudflare Web Analytics beacon `strategy="afterInteractive"` → `"lazyOnload"` (only loads
   when a token is set; not set locally, so no effect on local tests or Lighthouse).
Already in place, so no change: latin fonts preloaded, all fonts `font-display: swap`, Indic fonts split by `unicode-range`,
hero image `priority`, `next/image` with `sizes`, only 4 small client components.

## Screenshots
**None on disk right now.** Run 1 wrote full-page desktop + mobile screenshots of every sitemap page + 404 to
`reports/screenshots/site/` (`<page>.<desktop|mobile>.png`, e.g. `home.mobile.png`), and they were reviewed then; the run-2
chain deletes that folder's PNGs before testing, and the screenshot test was skipped after the failure, so the folder is empty.
Next e2e run with the workspace spec regenerates them.

## World-language wording
`reports/ASR_INDIC_SUMMARY.md` has measured numbers for 13 Indic languages only; its world-language sections (§4, §5) have
no numbers yet (§5 is a placeholder; `reports/data/asr_world_table.md` does not exist). So `seed/languages.ts` was **not
changed**: es/ar/pt/fr/id pages keep "not measured yet".

## NOT TESTED
- The two 2026-12-27 perf changes (no build allowed in this pass); Lighthouse after them.
- Lighthouse home mobile on build 2 (Chrome launch failed).
- Workspace e2e spec (`/byok` redirect) against any build; the 6 skipped tests on build 2; screenshots of build 2.
- Deployment to Cloudflare (`docs/DEPLOY_CLOUDFLARE.md` written, not executed); R2 media storage; Cloudflare analytics beacon.
- `/plans`: CMS redirect is shadowed by the app's `/plans` page (app-owned) — needs an owner decision (drop the seeded redirect or the app route).
- Locales other than en/hi; real testimonials and measured metrics (placeholders render only in preview).
- Admin flows by hand: live preview, `/site-analytics` view, editor publishing → revalidation on a production deploy.
- Real devices / Safari / Firefox (Chromium headless only).
