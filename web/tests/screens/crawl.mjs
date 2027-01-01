/**
 * Every-button crawl. Signs up a fresh Free account (real /api/auth/sign-up), seeds one project with words,
 * then on every app screen clicks every visible control one at a time (fresh page load before each click)
 * and records what happened:
 *   - errors: uncaught page errors, console errors, failed requests, HTTP 5xx (on load or after a click)
 *   - dead:   a click that changed nothing — no DOM change, no navigation, no request, no dialog, no popup
 * Controls that spend money or destroy data (sign out, delete, pay, upgrade, …) are listed as skipped.
 * Writes OUT (default crawl-report.json); exit 1 when any screen has errors or any control is dead.
 *   BASE=http://localhost:3000 TURNSTILE_TOKEN=… node tests/screens/crawl.mjs
 */
import { chromium } from '@playwright/test'
import fs from 'node:fs'
import { createHmac } from 'node:crypto'

const BASE = process.env.BASE || 'http://localhost:3000'
const OUT = process.env.OUT || 'crawl-report.json'
fs.mkdirSync(OUT.split('/').slice(0, -1).join('/') || '.', { recursive: true })
const SKIP = /sign ?out|log ?out|delete|remove|revoke|deactivate|close account|pay|buy|checkout|upgrade|subscribe|top.?up|razorpay|stripe/i
const CONTROLS = 'button, a[href], [role=button], [role=tab], [role=switch], [role=menuitem], input[type=checkbox], input[type=radio], select, summary'
// console noise that is not ours (browser/devtools/extension, React dev hints)
const IGNORE = /Download the React DevTools|favicon|ResizeObserver loop|net::ERR_ABORTED|status of 402/i // 402 = plan gate the UI explains

const browser = await chromium.launch()
const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } })
const report = { at: new Date().toISOString(), base: BASE, screens: [] }

const email = `crawl-${Date.now()}@example.test`
const su = await ctx.request.post(`${BASE}/api/auth/sign-up`, { timeout: 180_000, data: { email, password: 'Correct-Horse-Battery-9!', name: 'Crawl Bot', turnstileToken: process.env.TURNSTILE_TOKEN || '', deviceId: crypto.randomUUID() } })
if (!su.ok()) throw new Error(`sign-up ${su.status()} ${await su.text()}`)
const words = 'नमस्ते दोस्तों आज हम सीखेंगे कि कैसे एक अच्छा वीडियो बनाते हैं'.split(' ').map((t, i) => ({ text: t, start: 0.4 + i * 0.42, end: 0.76 + i * 0.42 }))
const pr = await ctx.request.post(`${BASE}/api/projects`, { timeout: 120_000, data: { title: 'Crawl project', language: 'hi', script: 'native', aspect: '9:16', status: 'done', words, durationSec: 5 } })
if (!pr.ok()) throw new Error(`project ${pr.status()} ${await pr.text()}`)
const pid = (await pr.json()).doc.id
// the first-run tour opens by itself on a new account; mark it seen so "Show me" is tested as a replay
await ctx.request.patch(`${BASE}/api/me/preferences`, { data: { tourDone: true } })

const TOOLS = ['captions', 'style', 'font', 'text', 'music', 'trim', 'ai', 'canvas', 'export']
const SCREENS = (process.env.SCREENS || ['/dashboard', '/new', '/styles', '/plans', '/settings', '/welcome', ...TOOLS.map((t) => `/editor/${pid}?tool=${t}`)].join(',')).split(',')

function watch(page, sink) {
  page.on('pageerror', (e) => sink.push(`pageerror: ${e.message.slice(0, 200)}`))
  page.on('console', (m) => m.type() === 'error' && !IGNORE.test(m.text()) && sink.push(`console: ${m.text().slice(0, 200)}`))
  page.on('requestfailed', (r) => !IGNORE.test(r.failure()?.errorText ?? '') && sink.push(`failed: ${r.method()} ${r.url().replace(BASE, '')} ${r.failure()?.errorText ?? ''}`))
  page.on('response', (r) => r.status() >= 500 && sink.push(`HTTP ${r.status()} ${r.request().method()} ${r.url().replace(BASE, '')}`))
}

async function open(url, sink) {
  const page = await ctx.newPage()
  watch(page, sink)
  await page.goto(BASE + url, { waitUntil: 'networkidle', timeout: 120_000 }).catch((e) => sink.push(`goto: ${e.message.slice(0, 160)}`))
  await page.waitForTimeout(400)
  // open every collapsible section so the controls inside are crawled too
  await page.evaluate(() => document.querySelectorAll('details').forEach((d) => (d.open = true))).catch(() => {})
  await page.waitForTimeout(100)
  return page
}

// While a modal is open only its contents can be used; otherwise the whole page.
const SCOPE = (page) => page.locator('[aria-modal]').count().then((n) => (n ? page.locator('[aria-modal]').last().locator(CONTROLS) : page.locator(CONTROLS)))

async function controls(page) {
  return (await SCOPE(page)).evaluateAll((els) =>
    els.map((el, i) => {
      const r = el.getBoundingClientRect()
      const st = getComputedStyle(el)
      // checkVisibility also sees content hidden by a closed <details> (content-visibility), which a box check misses
      const visible = r.width > 0 && r.height > 0 && st.visibility !== 'hidden' && st.display !== 'none' && (el.checkVisibility?.({ checkVisibilityCSS: true, contentVisibilityAuto: true }) ?? true)
      const label = (el.getAttribute('aria-label') || el.innerText || el.getAttribute('title') || el.getAttribute('href') || el.getAttribute('name') || el.tagName).trim().replace(/\s+/g, ' ').slice(0, 60)
      // the selected option of a segmented control (aria-pressed siblings) or tab list: clicking it again is a no-op
      const segSelected = el.getAttribute('aria-pressed') === 'true' && [...(el.parentElement?.children ?? [])].filter((x) => x.hasAttribute('aria-pressed')).length > 1
      const active = segSelected || el.getAttribute('aria-selected') === 'true' || el.getAttribute('aria-current') === 'page'
      return { i, label, tag: el.tagName.toLowerCase(), visible, active, disabled: el.disabled || el.getAttribute('aria-disabled') === 'true', href: el.getAttribute('href') }
    }),
  )
}

// Tiers: Free first, then (when RAZORPAY_WEBHOOK_SECRET is set) the same account upgraded to Pro through a
// signed test-mode Razorpay webhook, the same path a real payment takes.
const TIERS = (process.env.TIERS || 'free,pro').split(',')
async function upgrade(slug, paise) {
  const secret = process.env.RAZORPAY_WEBHOOK_SECRET
  if (!secret) return false
  const me = await (await ctx.request.get(`${BASE}/api/users/me`)).json()
  const body = JSON.stringify({ event: 'payment.captured', payload: { payment: { entity: { id: 'pay_crawl' + Date.now(), amount: paise, currency: 'INR', notes: { user_id: String(me.user.id), plan_slug: slug } } } } })
  const r = await ctx.request.post(`${BASE}/api/webhooks/razorpay`, { data: body, headers: { 'content-type': 'application/json', 'x-razorpay-signature': createHmac('sha256', secret).update(body).digest('hex') } })
  const s = await (await ctx.request.get(`${BASE}/api/me/summary`)).json()
  console.log(`upgrade to ${slug}: webhook ${r.status()}, plan now ${s.plan}`)
  return s.plan === slug
}
for (const tier of TIERS) {
if (tier === 'pro' && !(await upgrade('pro', 44900))) { console.log('pro tier skipped (no webhook secret or upgrade failed)'); if (process.env.RAZORPAY_WEBHOOK_SECRET) report.screens.push({ url: 'upgrade', tier, load_errors: ['upgrade to pro failed'], clicked: [], dead: [], errors: [], skipped: [], disabled: [], already_active: [] }); continue }
for (const url of SCREENS) {
  const screen = { tier, url, load_errors: [], clicked: [], dead: [], errors: [], skipped: [], disabled: [], already_active: [] }
  report.screens.push(screen)
  const p0 = await open(url, screen.load_errors)
  const list = (await controls(p0)).filter((c) => c.visible)
  await p0.close()
  for (const c of list) {
    if (c.disabled) { screen.disabled.push(c.label); continue }
    if (c.active) { screen.already_active.push(c.label); continue } // the selected tab / current page link
    if (SKIP.test(c.label) || (c.href && SKIP.test(c.href))) { screen.skipped.push(c.label); continue }
    const errs = []
    const page = await open(url, errs)
    const before = errs.length
    const el = (await SCOPE(page)).nth(c.i)
    const now = await el.evaluate((e) => (e.getAttribute('aria-label') || e.innerText || e.getAttribute('title') || e.getAttribute('href') || e.getAttribute('name') || e.tagName).trim().replace(/\s+/g, ' ').slice(0, 60)).catch(() => null)
    if (now !== c.label) { await page.close(); continue } // page renders differently on reload; not this control
    await page.evaluate(() => {
      window.__mut = 0
      new MutationObserver((m) => (window.__mut += m.length)).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true })
    })
    let requests = 0, dialog = false, popup = false, chooser = false
    page.on('request', () => requests++)
    page.on('dialog', (d) => { dialog = true; d.dismiss().catch(() => {}) })
    ctx.once('page', () => (popup = true))
    page.once('filechooser', () => (chooser = true))
    const startUrl = page.url()
    try {
      if (c.tag === 'select') {
        // pick the first enabled option that is not the current one (what a user can actually choose)
        const v = await el.evaluate((s) => [...s.options].find((o) => !o.disabled && o.value !== s.value)?.value ?? null)
        if (v === null) { screen.already_active.push(c.label + ' (no other choice)'); await page.close(); continue }
        await el.selectOption(v, { timeout: 3000 })
      }
      else await el.click({ timeout: 4000 })
    } catch (e) {
      errs.push(`click: ${e.message.split('\n')[0].slice(0, 160)}`)
    }
    await page.waitForTimeout(900)
    const mut = await page.evaluate(() => window.__mut ?? 0).catch(() => 1) // navigated away = changed
    const moved = page.url() !== startUrl
    const alive = mut > 0 || moved || requests > 0 || dialog || popup || chooser
    screen.clicked.push({ label: c.label, mut, moved, requests, dialog, popup, chooser })
    if (!alive) screen.dead.push(c.label)
    if (errs.length > before) screen.errors.push({ label: c.label, errors: errs.slice(before) })
    await page.close()
  }
  console.log(`[${tier}] ${url}: ${screen.clicked.length} clicked, ${screen.dead.length} dead, ${screen.errors.length} with errors, ${screen.load_errors.length} load errors, ${screen.skipped.length} skipped`)
  for (const d of screen.dead) console.log(`  DEAD  ${d}`)
  for (const e of screen.errors) console.log(`  ERROR ${e.label}: ${e.errors.join(' | ')}`)
  for (const e of screen.load_errors) console.log(`  LOAD  ${e}`)
}
}
await browser.close()
const bad = report.screens.reduce((n, s) => n + s.dead.length + s.errors.length + s.load_errors.length, 0)
report.problems = bad
fs.writeFileSync(OUT, JSON.stringify(report, null, 2))
console.log(`\n${report.screens.reduce((n, s) => n + s.clicked.length, 0)} controls clicked on ${report.screens.length} screens; ${bad} problems`)
process.exit(bad ? 1 : 0)
