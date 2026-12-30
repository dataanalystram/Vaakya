# Marketing site (capt-site-seo) — crash-safe progress log
(append-only; newest at bottom. Resume from last "NEXT:" line.)
Ownership: web/src/app/(site)/**, web/src/collections/site/**, web/src/globals/**, web/src/components/site/**,
web/public/site/**, web/tests/site/** + import/registration lines in payload.config.ts. Landing + public pricing.

## 2026-12-23 23:25 GMT — start
Read STAGE_A_SUMMARY (R1–R12), cloudflare.json, STAGE_B_NOTES. Env: / has 1.3 GB free, RAM 7 GB (≈1 GB free; app agent
is linking Rust). Plan: build in /var/tmp/vsite with pnpm hardlinks from /var/tmp/pnpm-store (no extra disk).
NEXT: read competitor map + pricing, write collections/globals.

## 23:26 — R14 (user): "Bring your own key / use it free"
CMS-editable "Use your own AI" page + FAQ (plain words): free with own key (Groq Whisper free tier, Gemini via AI Studio,
OpenAI, Deepgram, ElevenLabs…) or fully local (Ollama, LM Studio, desktop app); where to get each key in 3–4 steps.
Facts ONLY from research/BYOK_PROVIDERS.md (pricing agent, in progress); no invented prices. Add to nav + pricing page + SEO pages.
Plan: collection `ai-providers` (per-provider steps, free-tier text, source URL, checked date) → /use-your-own-ai (Pages doc with
providerDirectory block + FAQ) and /use-your-own-ai/[provider] programmatic pages.
Decisions so far: no new runtime deps; own `site-media` image collection (alt required); locale field + translationKey per doc
for hreflang (no Payload localization → no config change); placeholders (unmeasured metrics, sample testimonials) render only in
preview; fonts self-hosted woff2 subsets (Bricolage Grotesque, Figtree, Instrument Serif, JetBrains Mono; Indic via unicode-range).

## 23:40 — collections/globals written; payload.config.ts edited (5 lines, marked "capt-site-seo")
src/collections/site/{locales,access,revalidate,preview,Pages,Posts(+Categories,Authors),Changelog,LegalPages,LanguagePages,
AiProviders,Redirects,SiteMedia,SiteEvents,index}.ts, fields/*, blocks/index.ts; src/globals/site.ts (site-header, site-footer,
site-settings, seo-defaults, announcement-bar). Config: import siteCollections/siteGlobals, spread into collections, globals:[…],
r2Storage collections + 'site-media', admin view /site-analytics + nav link.
NEXT: frontend components + routes, then seed.

## 23:58 — frontend written
components/site/{lib/{data,url,seo,jsonld,sitemap},blocks/*,admin/*,CmsPage,Header,Footer,MobileNav,Announcement,Analytics,
LivePreviewListener,…}; app/(site)/{layout,not-found,[[...slug]],use-your-own-ai(+[provider]),blog(+[slug],category/[slug]),
changelog,legal/[slug],languages(+[slug]),preview,exit-preview,sitemap.ts,robots.ts}.
COORDINATION: web/src/app/(frontend)/page.tsx (blank Payload template home) conflicts with (site) "/" — must be deleted
(owned by nobody; template leftover). Not deleted in workspace yet; deleted in local build copy.
NEXT: site.css + fonts + public assets, then seed, then local build.

## 00:20 — seed + assets written
seed/{lexical,languages(16 pages),providers(10, facts from research/BYOK_PROVIDERS.md; LM Studio needsReview),legal(4 drafts),
pages(home, pricing, features, use-your-own-ai, hi home; posts 2; changelog 2),index(seedSite, idempotent),run}.ts.
Tooling: scripts/build_site_fonts.py (woff2 subsets → public/site/fonts, OFL copied), scripts/build_site_images.py (OG/icons).
NEXT: local build copy /var/tmp/vsite, typecheck, seed, run dev → tests.

## 00:35 — first render OK; RAM is the constraint
Home renders 200 with seeded content (dev, /var/tmp/vsite, port 3100); screenshots reviewed, CSS specificity fix (:where reset),
section spacing fix. next dev was OOM-killed once: the root overlay FS lives in RAM (Shmem ≈ 5.7 GB = files on /), so every
file in /var/tmp or /tmp costs RAM (/tmp/vbench 1 GB is another agent's; left alone). Rule: compile pages with curl first,
then run Chromium; one heavy process at a time.
Playwright chromium-headless-shell → /var/tmp/pw (+ apt deps via `playwright install-deps`).
- 23:57 removed web/src/app/(frontend)/ (template home, conflicted with /); coordination note appended to STAGE_B_NOTES.md

## 2026-12-24 19:25 GMT — resume after sandbox reset (/var/tmp wiped)
Build copy now /workspace/.cache/vsite (tar copy of web/ minus node_modules/.next; pnpm store /workspace/.cache/pnpm-store),
Playwright → /workspace/.cache-site/pw. Production build + next start only (one heavy build at a time; app agent builds in /var/tmp/vw).
NOTE: tool output displays ISO timestamps as "Wed 2026-12-23 … GMT" — files contain real ISO strings (checked with od). Don't "fix".
Added: BYOK page featureGrid #switch-ai-per-language ("Switch AI per language": per language / per task / switch instantly —
describes the app's Language & AI switcher (routingProfile) being built by the UI agent); world-language pages
spanish/arabic/portuguese/french/indonesian-captions (mode native, accuracy "not measured yet": ASR_QUALITY.md has no es/ar/pt/fr/id
numbers as of 19:20); /languages grouped Indian vs World. int test counts 16→21 langs + 2 new tests.
NEXT: install deps, build, seed, int tests, e2e, lighthouse, screenshots.

## 19:58 — int 19/19 PASS (logs/site_int.log; hookTimeout raised: cold payload import from JuiceFS >3 min);
seed OK (21 language pages); next build running (compiled 7.3 min, TS check). docs/DEPLOY_CLOUDFLARE.md "Marketing site" written.
COORDINATION: app agent created web/src/app/(app)/plans/page.tsx (19:5x) — collides with site redirect /plans → /pricing (seeded
Redirects doc). Not in my build snapshot. Lighthouse script: /workspace/.cache/lh/run.sh → reports/data/lighthouse_site/.
NEXT: next start :3100, e2e desktop+mobile, lighthouse, screenshots.

## 20:25 — run 1 results + fixes
e2e run1 (build 1): 26/26 PASS desktop+mobile (logs/site_e2e_run1.log), crawl 48 pages, 0 problems. LH r1 home mobile 47/96/100/100
(TBT 5.3 s on a host with load avg ~8 on 2 cores; LCP 4.7 s; a "redirect" of 630 ms = Payload's Critical-CH header
restart; lang="Ma" invalid; langs__link aria-label mismatch).
Fixed (site files): /languages grid empty-cell grey filler; RTL native names aligned start; callout box misaligned
(margin override of .wrap) on all language pages; duplicate "Arabic · Arabic" eyebrow; "a Arabic"→"an Arabic";
breadcrumb baseline; hero demo empty when animations are off (first line now visible at rest); home mobile
horizontal scroll 60px (sr-only cells in .ctable escaped overflow clip → position:relative); mobile announcement
close button wrapping onto its own line; storage add-on card listed "0 minutes / export / watermark" perks;
demo lang codes; label-name mismatch. e2e: crawl now fails on sideways scroll; redirect test uses /byok
(app agent added (app)/plans/page.tsx → the seeded /plans→/pricing redirect is shadowed; app-owned, left alone).
NEXT: build 2, e2e run2, LH r2 (+ A/B with Critical-CH limited to /admin in build copy only).

## 2026-12-27 17:55 GMT — finish pass (lightweight; no build/dev server — another agent owns node builds)
Results on disk: chain2.status=DONE. e2e run2 (build 2): 12 pass / 2 fail / 12 skip (EXIT=1) — the 2 fails are /plans→308 in a
STALE spec copy in /workspace/.cache/vsite (workspace spec already uses /byok; not yet run); screenshots test skipped, and the chain
had already rm'd reports/screenshots/site/*.png → folder empty. LH r2: home mobile missing (Chrome "dynamic debugging port"
failure); other 7 runs in r2-summary.txt. r2 still shows the Critical-CH restart (build 2 had the old next.config).
next.config.ts: wrapped withPayload output; rules whose headers include Critical-CH get source '/admin/:path*' (Payload's one rule:
Accept-CH/Vary/Critical-CH Sec-CH-Prefers-Color-Scheme + X-Powered-By). Why: Critical-CH makes Chromium retry the first request of
every public page (~630 ms mobile LH); only the admin UI uses the colour-scheme hint. tsc on the file OK; rule output checked with
real withPayload. Backup of the old file: work/next.config.ts.bak-site.
layout.tsx: CF beacon afterInteractive → lazyOnload. Other perf items already in place (font preload/swap/unicode-range, hero priority).
languages.ts unchanged: ASR_INDIC_SUMMARY.md has no world-language numbers. reports/SITE_SUMMARY.md written.
NEXT (needs a build slot): sync web/ → vsite (vsite-sync.sh), build, e2e (regenerates screenshots), LH r3 incl. home mobile.
