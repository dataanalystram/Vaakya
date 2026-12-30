import { expect, test, type Page } from '@playwright/test'
import fs from 'node:fs'
import path from 'node:path'

/**
 * Crawls the whole public site from "/" + sitemap.xml, and on every page checks: HTTP 200, no console errors,
 * one <h1>, lang, title, description, canonical, OG image, parseable JSON-LD, alt on every image, every in-page
 * #anchor exists and every internal link resolves (no 404s). Then exercises every button/interactive control.
 */
const APP_PATHS = [/^\/sign-in/, /^\/sign-up/] // served by the app (other agent); reported, not owned here
const SHOTS = process.env.SITE_SHOTS_DIR || ''
const REPORT = process.env.SITE_LINK_REPORT || ''

function trackErrors(page: Page) {
  const errors: string[] = []
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text())
  })
  page.on('pageerror', (e) => errors.push(String(e)))
  return errors
}

async function sitemapPaths(page: Page): Promise<string[]> {
  const res = await page.request.get('/sitemap.xml')
  expect(res.status()).toBe(200)
  const xml = await res.text()
  return [...xml.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => new URL(m[1]).pathname)
}

test.describe.configure({ mode: 'serial' })

test('crawl: every page healthy, every link resolves', async ({ page, baseURL }, info) => {
  test.setTimeout(900_000)
  const errors = trackErrors(page)
  const queue = new Set<string>(['/', ...(await sitemapPaths(page))])
  const seen = new Set<string>()
  const linkStatus = new Map<string, number>()
  const appLinks = new Map<string, number>()
  const problems: string[] = []
  while (queue.size) {
    const p = [...queue][0]
    queue.delete(p)
    if (seen.has(p)) continue
    seen.add(p)
    errors.length = 0
    const res = await page.goto(p, { waitUntil: 'load' })
    if (res?.status() !== 200) {
      problems.push(`${p}: HTTP ${res?.status()}`)
      continue
    }
    await page.waitForLoadState('networkidle').catch(() => {})
    const facts = await page.evaluate(() => {
      const q = (s: string) => document.querySelector(s)
      const ld: string[] = []
      for (const s of document.querySelectorAll('script[type="application/ld+json"]')) ld.push(s.textContent || '')
      return {
        h1: document.querySelectorAll('h1').length,
        lang: document.documentElement.lang,
        title: document.title,
        desc: q('meta[name="description"]')?.getAttribute('content') || '',
        canonical: q('link[rel="canonical"]')?.getAttribute('href') || '',
        og: q('meta[property="og:image"]')?.getAttribute('content') || '',
        twitter: q('meta[name="twitter:card"]')?.getAttribute('content') || '',
        ld,
        imgsNoAlt: [...document.querySelectorAll('img')].filter((i) => !i.hasAttribute('alt')).length,
        hrefs: [...document.querySelectorAll('a[href]')].map((a) => a.getAttribute('href') || ''),
        ids: [...document.querySelectorAll('[id]')].map((e) => e.id),
        overflowX: document.documentElement.scrollWidth - document.documentElement.clientWidth,
      }
    })
    const where = `${p}`
    if (facts.h1 !== 1) problems.push(`${where}: ${facts.h1} <h1>`)
    if (!facts.lang) problems.push(`${where}: no lang`)
    if (!facts.title) problems.push(`${where}: no title`)
    if (!facts.desc) problems.push(`${where}: no meta description`)
    if (!facts.canonical) problems.push(`${where}: no canonical`)
    if (!facts.og) problems.push(`${where}: no og:image`)
    if (facts.twitter !== 'summary_large_image') problems.push(`${where}: no twitter card`)
    if (facts.overflowX > 0) problems.push(`${where}: page scrolls sideways by ${facts.overflowX}px`)
    if (facts.imgsNoAlt) problems.push(`${where}: ${facts.imgsNoAlt} img without alt`)
    for (const raw of facts.ld) {
      try {
        const j = JSON.parse(raw)
        for (const node of [j].flat()) if (!node['@context'] || !node['@type']) problems.push(`${where}: JSON-LD node missing @context/@type`)
      } catch {
        problems.push(`${where}: JSON-LD does not parse`)
      }
    }
    for (const href of facts.hrefs) {
      if (href.startsWith('#')) {
        if (href.length > 1 && !facts.ids.includes(href.slice(1))) problems.push(`${where}: anchor ${href} missing`)
        continue
      }
      if (/^(mailto:|tel:)/.test(href)) continue
      const u = new URL(href, baseURL)
      if (u.origin !== new URL(baseURL!).origin) continue
      const target = u.pathname
      if (target.startsWith('/admin') || target.startsWith('/api')) continue
      if (APP_PATHS.some((r) => r.test(target))) {
        if (!appLinks.has(target)) appLinks.set(target, (await page.request.get(target, { maxRedirects: 0 })).status())
        continue
      }
      if (!linkStatus.has(target)) {
        const st = (await page.request.get(target)).status()
        linkStatus.set(target, st)
        if (st >= 400) problems.push(`${where}: link ${target} → ${st}`)
      }
      if (!seen.has(target)) queue.add(target)
    }
    if (errors.length) problems.push(`${where}: console errors: ${errors.join(' | ').slice(0, 300)}`)
  }
  if (REPORT) fs.writeFileSync(REPORT.replace('.json', `-${info.project.name}.json`), JSON.stringify({ pages: [...seen], internalLinks: Object.fromEntries(linkStatus), appLinks: Object.fromEntries(appLinks), problems }, null, 2))
  info.annotations.push({ type: 'pages crawled', description: String(seen.size) })
  info.annotations.push({ type: 'app-owned links', description: JSON.stringify(Object.fromEntries(appLinks)) })
  expect(problems, problems.join('\n')).toEqual([])
  expect(seen.size).toBeGreaterThan(40)
})

test('sitemap.xml + robots.txt are valid and consistent', async ({ page }) => {
  const xml = await (await page.request.get('/sitemap.xml')).text()
  expect(xml.startsWith('<?xml')).toBe(true)
  const urls = [...xml.matchAll(/<url>([\s\S]*?)<\/url>/g)].map((m) => m[1])
  expect(urls.length).toBeGreaterThan(30)
  const locs = new Set<string>()
  for (const u of urls) {
    const loc = /<loc>([^<]+)<\/loc>/.exec(u)![1]
    expect(locs.has(loc)).toBe(false)
    locs.add(loc)
    const lm = /<lastmod>([^<]+)<\/lastmod>/.exec(u)
    if (lm) expect(lm[1]).toMatch(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/)
  }
  // hreflang reciprocity: every alternate target lists the same set back
  const alt = (u: string) => [...u.matchAll(/hreflang="([^"]+)" href="([^"]+)"/g)].map((m) => `${m[1]}=${m[2]}`).sort()
  for (const u of urls) {
    const a = alt(u)
    if (!a.length) continue
    for (const pair of a) {
      const href = pair.split('=').slice(1).join('=')
      const other = urls.find((x) => x.includes(`<loc>${href}</loc>`))
      expect(other, `alternate ${href} must be in sitemap`).toBeTruthy()
      expect(alt(other!)).toEqual(a)
    }
  }
  const robots = await (await page.request.get('/robots.txt')).text()
  expect(robots).toMatch(/User-agent: \*/)
  expect(robots).toMatch(/Disallow: \/admin/)
  expect(robots).toMatch(/Sitemap: .*\/sitemap\.xml/)
})

test('hreflang tags on home (en ↔ hi)', async ({ page }) => {
  await page.goto('/')
  const links = await page.locator('link[rel="alternate"][hreflang]').evaluateAll((ls) => ls.map((l) => `${l.getAttribute('hreflang')} ${new URL(l.getAttribute('href')!).pathname}`))
  expect(links).toEqual(expect.arrayContaining(['en /', 'hi /hi', 'x-default /']))
  await page.goto('/hi')
  await expect(page.locator('[lang="hi"] h1')).toContainText('कैप्शन')
})

test('every button works: menu, announcement, FAQ, skip link', async ({ page }, info) => {
  const errors = trackErrors(page)
  await page.goto('/')
  // skip link is the first focusable thing
  await page.keyboard.press('Tab')
  await expect(page.locator('.skip')).toBeFocused()
  await page.keyboard.press('Enter')
  await expect(page).toHaveURL(/#main$/)
  // FAQ: every question opens and closes
  const items = page.locator('details.faq__item')
  const n = await items.count()
  expect(n).toBeGreaterThan(3)
  for (let i = 0; i < n; i++) {
    const s = items.nth(i).locator('summary')
    await s.click()
    await expect(items.nth(i)).toHaveAttribute('open', '')
    await s.click()
    await expect(items.nth(i)).not.toHaveAttribute('open', '')
  }
  // mobile menu (only rendered visible on narrow screens)
  const toggle = page.locator('.mnav__toggle')
  if (await toggle.isVisible()) {
    await toggle.click()
    await expect(toggle).toHaveAttribute('aria-expanded', 'true')
    await expect(page.locator('.mnav__panel')).toBeVisible()
    await page.keyboard.press('Escape')
    await expect(toggle).toHaveAttribute('aria-expanded', 'false')
    await toggle.click()
    await page.locator('.mnav__panel a', { hasText: 'Pricing' }).click()
    await expect(page).toHaveURL(/\/pricing$/)
    await expect(page.locator('.mnav__panel')).toBeHidden()
    await page.goto('/')
  }
  // announcement dismiss persists
  const bar = page.locator('.announce')
  await expect(bar).toBeVisible()
  await page.locator('.announce__close').click()
  await expect(bar).toHaveCount(0)
  await page.reload()
  await expect(page.locator('.announce')).toHaveCount(0)
  // every <button> on the main pages is accounted for (no unknown, possibly dead buttons)
  for (const p of ['/', '/pricing', '/use-your-own-ai', '/languages/hindi-captions', '/blog', '/legal/privacy']) {
    await page.goto(p)
    const unknown = await page.locator('button').evaluateAll((bs) => bs.filter((b) => !b.matches('.mnav__toggle, .announce__close')).map((b) => b.outerHTML.slice(0, 80)))
    expect(unknown, `unhandled buttons on ${p}`).toEqual([])
  }
  expect(errors).toEqual([])
  info.annotations.push({ type: 'buttons', description: 'mnav toggle, announcement close, FAQ summaries, skip link' })
})

test('every CTA/link on home navigates somewhere real', async ({ page }) => {
  await page.goto('/')
  const hrefs = await page.locator('main a[href], header a[href], footer a[href]').evaluateAll((as) => [...new Set(as.map((a) => a.getAttribute('href')!))])
  expect(hrefs.length).toBeGreaterThan(20)
  for (const h of hrefs) {
    if (h.startsWith('#')) continue
    if (/^https?:/.test(h)) continue
    if (APP_PATHS.some((r) => r.test(h))) continue
    const st = (await page.request.get(h)).status()
    expect(st, h).toBeLessThan(400)
  }
})

test('first-party analytics: pageview, CTA click and sign-up start are sent (and GPC is respected)', async ({ page, browser }) => {
  const sent: any[] = []
  await page.route('**/api/site-events/track', async (route) => {
    sent.push(JSON.parse(route.request().postData() || '{}'))
    await route.continue()
  })
  await page.goto('/')
  await expect.poll(() => sent.filter((e) => e.type === 'pageview').length).toBeGreaterThan(0)
  const cta = page.locator('.hero a[data-track="hero_start_free"]')
  await cta.evaluate((a) => a.addEventListener('click', (e) => e.preventDefault(), { once: true }))
  await cta.click()
  await expect.poll(() => sent.map((e) => e.type)).toEqual(expect.arrayContaining(['cta_click', 'signup_start']))
  expect(sent.find((e) => e.type === 'cta_click').label).toBe('hero_start_free')
  expect(sent.every((e) => /^[a-z0-9]{8,40}$/.test(e.sid))).toBe(true)
  // Global Privacy Control → nothing is sent
  const ctx = await browser.newContext()
  await ctx.addInitScript(() => Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true }))
  const p2 = await ctx.newPage()
  let n = 0
  await p2.route('**/api/site-events/track', (r) => {
    n++
    return r.fulfill({ status: 204 })
  })
  await p2.goto(new URL('/', page.url()).toString())
  await p2.waitForTimeout(1500)
  expect(n).toBe(0)
  await ctx.close()
})

test('redirects, 404 and preview guard', async ({ page }) => {
  // CMS redirect (seeded). /plans is not used here: the app now serves its own /plans page (app-owned route).
  const r = await page.request.get('/byok', { maxRedirects: 0 })
  expect(r.status()).toBe(308)
  expect(r.headers()['location']).toMatch(/\/use-your-own-ai$/)
  const nf = await page.goto('/this-does-not-exist')
  expect(nf?.status()).toBe(404)
  await expect(page.locator('h1')).toContainText('no subtitles')
  expect((await page.request.get('/preview?path=/&secret=wrong')).status()).toBe(401)
  expect((await page.request.get('/preview?path=//evil.com&secret=x')).status()).toBe(400)
})

test('pricing page shows plans from the Plans collection + BYOK note', async ({ page }) => {
  await page.goto('/pricing')
  const plans = page.locator('.plan')
  expect(await plans.count()).toBeGreaterThanOrEqual(6)
  await expect(page.locator('.plan', { hasText: 'Creator' })).toContainText('₹249')
  await expect(page.locator('.plans__byok')).toContainText('don’t use your minutes')
  await expect(page.locator('.plans__byok a')).toHaveAttribute('href', '/use-your-own-ai')
  const ctas = await page.locator('.plan__cta').evaluateAll((as) => as.map((a) => a.getAttribute('href')))
  for (const h of ctas) expect(h).toMatch(/^\/sign-up\?plan=[a-z0-9-]+$/)
})

test('use-your-own-ai: providers with 3–4 steps, guides, FAQ (R14)', async ({ page }) => {
  await page.goto('/use-your-own-ai')
  const cards = page.locator('.prov')
  expect(await cards.count()).toBeGreaterThanOrEqual(8)
  for (const name of ['Groq', 'Google Gemini', 'OpenAI', 'Deepgram', 'ElevenLabs', 'Ollama', 'LM Studio']) await expect(page.locator('.prov__name', { hasText: name })).toBeVisible()
  await page.locator('.prov__name a', { hasText: 'Groq' }).click()
  await expect(page).toHaveURL(/\/use-your-own-ai\/groq$/)
  expect(await page.locator('.howto li').count()).toBeGreaterThanOrEqual(3)
  await expect(page.locator('a[href="https://console.groq.com/keys"]')).toHaveAttribute('rel', /noopener/)
  const ld = await page.locator('script[type="application/ld+json"]').allTextContents()
  expect(ld.join(' ')).toContain('"HowTo"')
})

test('use-your-own-ai: "Switch AI per language" explainer', async ({ page }) => {
  await page.goto('/use-your-own-ai')
  const sec = page.locator('#switch-ai-per-language')
  await expect(sec).toBeVisible()
  await expect(sec).toContainText('Switch AI per language')
  for (const t of ['Pick per language', 'Pick per task', 'Switch instantly']) await expect(sec.getByRole('heading', { name: t })).toBeVisible()
})

test('world-language pages: listed, honest about accuracy, Arabic is right-to-left', async ({ page }) => {
  await page.goto('/languages')
  const world = page.locator('.lang-group', { has: page.locator('#world-languages') })
  for (const n of ['Español', 'العربية', 'Português', 'Français', 'Bahasa Indonesia']) await expect(world.locator('.lang-index__native', { hasText: n })).toBeVisible()
  for (const slug of ['spanish-captions', 'arabic-captions', 'portuguese-captions', 'french-captions', 'indonesian-captions']) {
    await page.goto(`/languages/${slug}`)
    await expect(page.locator('.callout')).toContainText('not measured yet')
    await expect(page.locator('.callout')).not.toContainText('%')
    await expect(page.locator('.samples__roman')).toHaveCount(0)
  }
  await page.goto('/languages/arabic-captions')
  const dir = await page.locator('.samples__native').first().evaluate((el) => getComputedStyle(el).direction)
  expect(dir).toBe('rtl')
})

test('reduced motion: caption demo is static', async ({ browser }) => {
  const ctx = await browser.newContext({ reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } })
  const page = await ctx.newPage()
  await page.goto((process.env.SITE_URL || 'http://localhost:3100') + '/')
  const anim = await page.locator('.demo__line').first().evaluate((el) => getComputedStyle(el).animationName)
  const op = await page.locator('.demo__line').first().evaluate((el) => getComputedStyle(el).opacity)
  expect(anim).toBe('none')
  expect(op).toBe('1')
  await ctx.close()
})

test('screenshots (desktop + mobile) for visual review', async ({ page }, info) => {
  test.skip(!SHOTS, 'SITE_SHOTS_DIR not set')
  test.setTimeout(900_000)
  fs.mkdirSync(SHOTS, { recursive: true })
  // every page in the sitemap + the 404 page
  const pages = [...new Set(['/', ...(await sitemapPaths(page)), '/this-does-not-exist'])]
  for (const p of pages) {
    await page.goto(p)
    await page.waitForLoadState('networkidle').catch(() => {})
    await page.evaluate(() => document.fonts.ready)
    const name = (p === '/' ? 'home' : p.slice(1).replace(/\//g, '_')) + `.${info.project.name}.png`
    await page.screenshot({ path: path.join(SHOTS, name), fullPage: true, animations: 'disabled' })
  }
})
