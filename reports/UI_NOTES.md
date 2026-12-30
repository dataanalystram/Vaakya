# UI (app) — crash-safe progress log
(append-only; newest at bottom. Resume from last "NEXT:" line.)

## 2026-12-24 19:15 GMT — start
Scope: next build + tsc, /sign-in /sign-up, /new, /editor/[id], Language & AI switcher (routingProfile), help+tour, tests, screenshots.
Sandbox reset: /var/tmp empty. Copying web → /var/tmp/vw (sync_web.py) + node_modules via cp -a in background.
NEXT: read existing (app) code + endpoints.

## 19:35 — build copy moved to /workspace/.cache/vw
/ is RAM-backed (tmpfs, ~7.9 GB shared with other agents) → tsc got OOM-killed. Build copy now /workspace/.cache/vw
(`VW_DST=/workspace/.cache/vw python3 scripts/sync_web.py to|back`; sync_web.py now honours VW_DST), pnpm store
/workspace/.cache/pnpm-store. package.json was missing deps the code already imports (jose, hash-wasm,
@payloadcms/db-d1-sqlite, @payloadcms/storage-r2, @opennextjs/cloudflare) — added (lock updated) .
Baseline tsc (before my changes): only those missing modules + transcribe.ts audioUpload (stale payload-types).
NEXT: lib/languages.ts + routing profile (Users.routingProfile, /api/me/routing), then /new, /editor.

## 20:05 — first desktop screenshots (dev server, next dev on /workspace/.cache/vw)
reports/screenshots/app/desktop-{sign-in,sign-up,welcome,dashboard-tour,dashboard,settings-ai}.png. Hydration warning on
/sign-in (attribute mismatch, cosmetic) — investigate. Fixes from viewing: empty meter (0 of 0) drew a full bar → 0%;
Next dev indicator overlapped the sidebar tip → devIndicators:false.
Dev setup: engine = old debug vaakya-server (VAAKYA_ASR=fake, 127.0.0.1:8787, media /workspace/.cache/eng/media);
dev DB on /var/tmp (sqlite on JuiceFS made sign-up >30 s). Site catch-all [[...slug]] compiles for >5 min in dev — avoid
hitting non-app paths while shooting.
Written (not yet compiled): lib/languages.ts, lib/routing.ts, lib/app/routing-endpoints.ts (/api/me/routing GET/PUT/PATCH),
Users.routingProfile, transcribe routing, trim-plan + ranged source endpoints, trim-toggle fix (stored the wrapper object
instead of the plan → second toggle would fail), /new, /editor/[id], /settings, /plans, /styles, _ui/{upload,language-ai,
lang-picker,editor-model}, tests/int/routing.int.spec.ts, tests/screens/shoot.mjs.
NEXT: tsc, fix; shoot new screens; int tests; next build.

## 20:30 — tsc clean for app code; editor/new/settings screenshots
tsc (logs/ui_tsc1.log): 0 errors in src/ (only 4 stale .next/dev/types validator lines for routes created after the dev
server generated them). Desktop shots added: settings-language-ai, new, editor, editor-{style,trim,music,export}.
Visual fixes after viewing: panel children were flex-shrunk (search input squashed) → .panel>*{flex-shrink:0}; disabled
segmented buttons looked enabled → opacity; idle preview showed no caption before first word → show first line;
ruler ticks ran past the end.
Added sign-up funnel POST /api/site-events/track {type:'signup_complete'} + ?lang→preferences, ?plan→/plans after welcome.
Functional smoke script tests/screens/smoke.mjs (every UI endpoint; real engine, fake ASR) running → reports/data/app_smoke.json.
NEXT: smoke result, mobile shots, int tests (auth/app/routing), next build.

## 20:47 — functional smoke 24/24 (logs/ui_smoke3.log, reports/data/app_smoke.json)
Found + fixed: root endpoints /api/uploads/* were shadowed by the `uploads` collection's REST routes (POST → 403 "not
allowed") — the resumable upload API had never worked over HTTP (only unit-called). Moved to /api/media-uploads/*.
Same shadowing for GET /api/plans (returns collection docs) → /plans page reads docs. Transcribe without media → 409
(was 500). Payload config is cached by `next dev`: endpoint changes need a dev-server restart.
Fake ASR (no VAAKYA_FAKE_WORDS) returns 0 words → smoke seeds words by PATCH for the editor steps.
NEXT: desktop+mobile shots of all screens, int tests, next build.

## 2026-12-27 17:55 GMT — session 2 start (tasks 1-9: tsc, next build, int tests, API keys UI, providers→engine, trimPlan export, sign-in hydration, shots, smoke)
Build copy /workspace/.cache/vw; sync to before each step.

## 18:12 — tsc baseline (before session-2 edits) clean: logs/ui_tsc2.log EXIT=0 (~15 min: JuiceFS cold reads, other agents' cargo/asr_eval)
Edits written: Settings>API keys (_ui/api-keys.tsx), providers→engine (byok/route.ts userProviders; transcribe.ts; export-captions roman via /v1/text when routed),
Auto Trim on export (lib/app/trim.ts, render endpoint), /plans → server page with 308 to /pricing when signed out (plans-client.tsx),
seed: CMS /plans redirect removed + deleted if present (site.int expects 4 redirects), tests: export-trim.int.spec.ts, routing providers asserts.
NEXT: tsc on edits

## 18:50 — tsc on edits clean (logs/ui_tsc3.log EXIT=0). next build running (logs/ui_build.log): compiled in 11.3 min (2 cores shared with other agents' asr_eval/cargo), now in TypeScript stage.

## 19:05 — build 1 failed at prerender /blog: 'no such table: posts' (/var/tmp wiped by sandbox reset → empty dev DB). Not a code error. Rebuilding with DATABASE_URL=/var/tmp/vw-build.db (copy of seeded /workspace/.cache/site-int.db).

## 18:45 GMT (real clock; the 18:50/19:05 headings above were mis-stamped, read them as ~18:20/~18:30) — int tests
Run 1 (logs/ui_int1.log, concurrent with next build): app 10/10, routing 5/5 (incl. new providers asserts), export-trim 2/2 (new);
auth: beforeAll hook timed out at 180 s (cold Payload init under build contention) → 16 skipped. Rerun alone (logs/ui_int2.log): auth 16/16 EXIT=0.
Total 33/33 passing across the 4 files; no code fixes needed for the existing suites.
Build 2 (seeded DB copy) compiled in 8.1 min, TypeScript stage running.

## 18:55 GMT — next build EXIT=0 (logs/ui_build.log; compile 8.1 min + TS 7.9 min; DB = copy of seeded site-int.db for prerender)
Prod server: next start :3000 on /workspace/.cache/vw, DB /var/tmp/vw-prod.db (copy of the schema-pushed int DB; site content empty),
engine /var/tmp/vaakya-server (copy of /workspace/.cache/vaakya-target/debug build, VAAKYA_ASR=fake) :8787.
curl: GET /plans signed-out → 308 Location /pricing ✓; /sign-in 200.

## 2026-12-27 19:30 GMT — session 3: re-verify after post-build source edits
Post-build edits (newer than logs/ui_build.log): _ui/api-keys.tsx, _ui/kit.tsx, _ui/language-ai.tsx, app.css (mobile editor single column,
header, Language&AI container query), dashboard/page.tsx, editor/[id]/page.tsx, settings/page.tsx, lib/routing.ts. Synced to build copy.
Killed leftover `next dev -p 3001` (+ its payload generate:types child). Engine :8787 up (fake ASR, /health ok).
tsc running → logs/ui_tsc4.log.
NEXT: tsc result → next build → int (auth, app, routing, export-trim, site) → shots → smoke → site.

## 19:58 GMT — tsc + next build on the post-edit sources
tsc --noEmit: EXIT=0, 0 errors (logs/ui_tsc4.log). next build: EXIT=0 (logs/ui_build2.log; compile 10.2 min + TypeScript 10.0 min,
DATABASE_URL=/var/tmp/vw-build.db = copy of seeded /workspace/.cache/site-int.db). Int specs running → logs/ui_int3.log, logs/ui_site_int3.log.
