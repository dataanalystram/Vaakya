/**
 * App screenshots (desktop 1440×900 + mobile 390×844) → reports/screenshots/app/.
 * Usage: BASE=http://localhost:3000 OUT=<dir> SCREENS=sign-in,dashboard,... node tests/screens/shoot.mjs
 * Signs up a fresh account through the real /api/auth/sign-up, seeds one project with words through the
 * real REST API when the editor is requested, and records console errors + failed requests per screen.
 */
import { chromium } from '@playwright/test'
import fs from 'node:fs'
import path from 'node:path'

const BASE = process.env.BASE || 'http://localhost:3000'
const OUT = process.env.OUT || path.resolve('screenshots')
const WANT = (process.env.SCREENS || 'sign-in,sign-up,welcome,dashboard,settings-ai').split(',')
const MOBILE = process.env.MOBILE !== '0'
fs.mkdirSync(OUT, { recursive: true })

const browser = await chromium.launch()
const report = []

async function session(viewport, mobile) {
  const ctx = await browser.newContext({ viewport, deviceScaleFactor: 1, isMobile: mobile, hasTouch: mobile })
  return ctx
}

async function signUp(ctx) {
  const email = `shot-${Date.now()}-${Math.random().toString(16).slice(2, 6)}@example.test`
  const r = await ctx.request.post(`${BASE}/api/auth/sign-up`, { timeout: 180_000, data: { email, password: 'Correct-Horse-Battery-9!', name: 'Asha Rao', turnstileToken: process.env.TURNSTILE_TOKEN || '', deviceId: crypto.randomUUID() } })
  if (!r.ok()) throw new Error(`sign-up ${r.status()} ${await r.text()}`)
  return email
}

async function seedProject(ctx) {
  const words = 'नमस्ते दोस्तों आज हम सीखेंगे कि कैसे एक अच्छा वीडियो बनाते हैं तो चलिए शुरू करते हैं'.split(' ').map((t, i) => ({ text: t, start: 0.4 + i * 0.42, end: 0.4 + i * 0.42 + 0.36 }))
  const r = await ctx.request.post(`${BASE}/api/projects`, { timeout: 120_000, data: { title: 'Chai pe charcha — ep 12', language: 'hi', script: 'native', aspect: '9:16', status: 'done', words, durationSec: 8.6, stylePreset: null } })
  if (!r.ok()) throw new Error(`project ${r.status()} ${await r.text()}`)
  return (await r.json()).doc.id
}

async function shot(page, name, url, opts = {}) {
  const errors = []
  const onConsole = (m) => m.type() === 'error' && errors.push(m.text().slice(0, 200))
  const onFail = (r) => errors.push(`FAILED ${r.method()} ${r.url().replace(BASE, '')} ${r.failure()?.errorText ?? ''}`)
  const onResp = (r) => r.status() >= 500 && errors.push(`HTTP ${r.status()} ${r.url().replace(BASE, '')}`)
  page.on('console', onConsole)
  page.on('requestfailed', onFail)
  page.on('response', onResp)
  await page.goto(BASE + url, { waitUntil: 'networkidle', timeout: 120_000 }).catch((e) => errors.push(`goto: ${e.message.slice(0, 120)}`))
  if (opts.after) await opts.after(page).catch((e) => errors.push(`after: ${e.message.slice(0, 160)}`))
  await page.waitForTimeout(opts.wait ?? 900)
  const file = path.join(OUT, `${name}.png`)
  await page.screenshot({ path: file, fullPage: Boolean(opts.full) })
  page.off('console', onConsole)
  page.off('requestfailed', onFail)
  page.off('response', onResp)
  report.push({ name, url, errors })
  console.log(`${name}: ${errors.length ? errors.join(' | ') : 'ok'}`)
}

for (const [label, viewport, mobile] of [['desktop', { width: 1440, height: 900 }, false], ...(MOBILE ? [['mobile', { width: 390, height: 844 }, true]] : [])]) {
  const anon = await session(viewport, mobile)
  const p0 = await anon.newPage()
  if (WANT.includes('sign-in')) await shot(p0, `${label}-sign-in`, '/sign-in')
  if (WANT.includes('sign-up')) await shot(p0, `${label}-sign-up`, '/sign-up?plan=pro&lang=hi')
  if (WANT.includes('forgot')) await shot(p0, `${label}-forgot-password`, '/forgot-password')
  if (WANT.includes('reset')) await shot(p0, `${label}-reset-password`, '/reset-password?token=invalid-token-for-screenshot')
  if (WANT.includes('verify')) await shot(p0, `${label}-verify-email`, '/verify-email?token=invalid-token-for-screenshot')
  if (WANT.includes('plans-anon')) {
    // signed-out /plans must answer 308 → /pricing (not rendered: /pricing is the marketing site)
    const r = await anon.request.get(`${BASE}/plans`, { maxRedirects: 0, timeout: 120_000 })
    const ok = r.status() === 308 && /\/pricing$/.test(r.headers()['location'] ?? '')
    report.push({ name: `${label}-plans-signed-out`, url: '/plans', errors: ok ? [] : [`expected 308 → /pricing, got ${r.status()} ${r.headers()['location'] ?? ''}`] })
    console.log(`${label}-plans-signed-out: ${r.status()} ${r.headers()['location'] ?? ''}`)
  }
  await anon.close()

  const ctx = await session(viewport, mobile)
  await signUp(ctx)
  const page = await ctx.newPage()
  if (WANT.includes('welcome')) await shot(page, `${label}-welcome`, '/welcome')
  if (WANT.includes('tour')) await shot(page, `${label}-dashboard-tour`, '/dashboard', { wait: 1800 })
  await ctx.request.patch(`${BASE}/api/me/preferences`, { data: { tourDone: true } })
  const pid = WANT.some((w) => w.startsWith('editor')) || WANT.includes('dashboard') ? await seedProject(ctx).catch((e) => (console.log('seed failed', e.message), null)) : null
  if (WANT.includes('dashboard')) await shot(page, `${label}-dashboard`, '/dashboard', { full: true })
  if (WANT.includes('settings-ai')) await shot(page, `${label}-settings-ai`, '/settings/ai', { full: true })
  if (WANT.includes('settings')) await shot(page, `${label}-settings-language-ai`, '/settings', { full: true })
  if (WANT.includes('settings-apikeys')) {
    await shot(page, `${label}-settings-apikeys-empty`, '/settings#api-keys', { after: async (pg) => pg.locator('#api-keys').scrollIntoViewIfNeeded() })
    await shot(page, `${label}-settings-apikeys-created`, '/settings#api-keys', {
      after: async (pg) => {
        await pg.locator('#api-keys').scrollIntoViewIfNeeded()
        await pg.fill('[data-testid="apikey-name"]', 'Claude Desktop')
        await pg.click('[data-testid="apikey-create"]')
        await pg.waitForSelector('[data-testid="apikey-fresh"]', { timeout: 60_000 })
        await pg.waitForSelector('[data-testid="apikey-row"]', { timeout: 60_000 })
        await pg.locator('[data-testid="apikey-fresh"]').scrollIntoViewIfNeeded()
      },
    })
    await shot(page, `${label}-settings-apikeys-revoke`, '/settings#api-keys', {
      after: async (pg) => {
        await pg.waitForSelector('[data-testid="apikey-row"]', { timeout: 60_000 })
        await pg.locator('#api-keys').scrollIntoViewIfNeeded()
        await pg.click('[data-testid="apikey-revoke"]')
        await pg.waitForSelector('[data-testid="apikey-revoke-confirm"]')
      },
    })
  }
  if (WANT.includes('new')) await shot(page, `${label}-new`, '/new', { full: true })
  if (WANT.includes('new-lang')) await shot(page, `${label}-new-language-picker`, '/new', { after: async (pg) => { await pg.click('[data-testid="lang-picker"]'); await pg.fill('[data-testid="lang-picker-search"]', 'ta') } })
  if (WANT.includes('plans')) await shot(page, `${label}-plans`, '/plans', { full: true })
  if (WANT.includes('styles')) await shot(page, `${label}-styles`, '/styles', { wait: 2500 })
  if (pid && WANT.includes('editor')) await shot(page, `${label}-editor`, `/editor/${pid}`, { wait: 2500 })
  for (const tool of ['style', 'font', 'trim', 'music', 'export', 'ai', 'text', 'captions']) {
    if (pid && WANT.includes(`editor-${tool}`)) await shot(page, `${label}-editor-${tool}`, `/editor/${pid}?tool=${tool}`, { wait: 2500 })
  }
  if (pid && WANT.includes('editor-trimmed')) {
    await ctx.request.post(`${BASE}/api/engine/projects/${pid}/trim-plan`, { timeout: 120_000 })
    await shot(page, `${label}-editor-trim-cuts`, `/editor/${pid}?tool=trim`, { wait: 2500 })
  }
  if (pid && WANT.includes('editor-word')) await shot(page, `${label}-editor-word-edit`, `/editor/${pid}`, { wait: 2500, after: async (pg) => { await pg.locator('[data-testid="word"]').nth(2).click(); await pg.locator('[data-testid="word"]').nth(4).dblclick() } })
  if (pid && WANT.includes('editor-tour')) {
    await ctx.request.patch(`${BASE}/api/me/preferences`, { data: { tourDone: false } })
    await shot(page, `${label}-editor-tour`, `/editor/${pid}`, { wait: 2500 })
  }
  await ctx.close()
}
fs.writeFileSync(path.join(OUT, `report-${Date.now()}.json`), JSON.stringify(report, null, 2))
await browser.close()
