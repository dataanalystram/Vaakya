/**
 * Marketing site: collections, access, seed, analytics endpoint, SEO outputs (metadata, sitemap, robots, JSON-LD).
 * Uses the real Payload config against a throwaway SQLite DB (DATABASE_URL).
 */
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const ctx = { disableRevalidate: true }

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'site-it-secret-0123456789'
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
  await (await import('@/collections/site/seed')).seedSite(payload)
})
afterAll(async () => payload?.destroy?.())

const count = async (collection: string, where?: object) => (await payload.count({ collection: collection as never, where: where as never, overrideAccess: true })).totalDocs

describe('seed', () => {
  it('creates real starter content and is idempotent', async () => {
    const before = { pages: await count('pages'), langs: await count('language-pages'), prov: await count('ai-providers'), legal: await count('legal-pages'), posts: await count('posts'), redirects: await count('redirects') }
    expect(before).toEqual({ pages: 5, langs: 21, prov: 10, legal: 4, posts: 2, redirects: 4 })
    const counts = await (await import('@/collections/site/seed')).seedSite(payload)
    expect(counts.pages).toBe(5)
    expect({ pages: await count('pages'), langs: await count('language-pages'), prov: await count('ai-providers') }).toEqual({ pages: 5, langs: 21, prov: 10 })
  })
  it('contains no competitor brand text anywhere in site content', async () => {
    const all: unknown[] = []
    for (const c of ['pages', 'posts', 'language-pages', 'ai-providers', 'legal-pages', 'changelog']) all.push((await payload.find({ collection: c as never, limit: 200, overrideAccess: true, depth: 0 })).docs)
    for (const g of ['site-header', 'site-footer', 'seo-defaults', 'announcement-bar']) all.push(await payload.findGlobal({ slug: g as never, overrideAccess: true }))
    expect(JSON.stringify(all).toLowerCase()).not.toMatch(/fluxo/)
  })
  it('metrics strip: every non-placeholder value has a source; unmeasured values are flagged placeholders', async () => {
    const home: any = (await payload.find({ collection: 'pages', where: { slug: { equals: 'home' }, locale: { equals: 'en' } }, overrideAccess: true })).docs[0]
    const m = home.layout.find((b: any) => b.blockType === 'metricsStrip')
    expect(m.items.length).toBeGreaterThan(2)
    for (const i of m.items) expect(i.source?.length).toBeGreaterThan(3)
    expect(m.items.some((i: any) => i.isPlaceholder)).toBe(true)
  })
  it('world-language pages (es, ar, pt, fr, id) exist and say accuracy is not measured yet — no invented numbers', async () => {
    const docs: any[] = (await payload.find({ collection: 'language-pages', where: { iso: { in: ['es', 'ar', 'pt', 'fr', 'id'] } }, limit: 20, overrideAccess: true })).docs
    expect(docs.map((d) => d.iso).sort()).toEqual(['ar', 'es', 'fr', 'id', 'pt'])
    for (const d of docs) {
      expect(d.mode).toBe('native')
      expect(d.quality.statement).toMatch(/not measured yet/)
      expect(d.quality.statement).not.toMatch(/\d+(\.\d+)?\s?%/)
      expect(JSON.stringify(d.faqs)).not.toMatch(/both scripts/)
      expect(d.related.length).toBeGreaterThan(0)
    }
  })
  it('Use-your-own-AI page explains switching AI per language/task', async () => {
    const byok: any = (await payload.find({ collection: 'pages', where: { slug: { equals: 'use-your-own-ai' }, locale: { equals: 'en' } }, overrideAccess: true })).docs[0]
    const b = byok.layout.find((x: any) => x.anchor === 'switch-ai-per-language')
    expect(b?.blockType).toBe('featureGrid')
    expect(b.eyebrow).toBe('Switch AI per language')
    expect(b.features.map((f: any) => f.title)).toEqual(['Pick per language', 'Pick per task', 'Switch instantly'])
  })
  it('BYOK providers carry a fact source + check date unless flagged for review (R14)', async () => {
    const docs: any[] = (await payload.find({ collection: 'ai-providers', limit: 50, overrideAccess: true })).docs
    for (const d of docs) {
      expect(d.steps.length).toBeGreaterThanOrEqual(3)
      expect(d.steps.length).toBeLessThanOrEqual(4)
      if (!d.needsReview) expect(d.factsSource && d.factsCheckedOn).toBeTruthy()
      else expect(d.freeTier ?? null).toBeNull()
    }
  })
})

describe('access + drafts', () => {
  it('anonymous users only see published pages; admins see drafts; versions are kept', async () => {
    const doc: any = await payload.create({ collection: 'pages', overrideAccess: true, context: ctx, draft: true, data: { title: 'Secret draft', slug: 'secret-draft', locale: 'en', _status: 'draft', layout: [{ blockType: 'richText', content: (await import('@/collections/site/seed/lexical')).md('hello') }] } as never })
    const anon = await payload.find({ collection: 'pages', where: { slug: { equals: 'secret-draft' } }, overrideAccess: false, draft: true })
    expect(anon.docs).toHaveLength(0)
    const admin = await payload.find({ collection: 'pages', where: { slug: { equals: 'secret-draft' } }, overrideAccess: false, user: { id: 1, role: 'admin', collection: 'users' } as never, draft: true })
    expect(admin.docs).toHaveLength(1)
    await payload.update({ collection: 'pages', id: doc.id, overrideAccess: true, context: ctx, data: { _status: 'published' } as never })
    expect((await payload.find({ collection: 'pages', where: { slug: { equals: 'secret-draft' } }, overrideAccess: false })).docs).toHaveLength(1)
    const versions = await payload.findVersions({ collection: 'pages', where: { parent: { equals: doc.id } }, overrideAccess: true })
    expect(versions.totalDocs).toBeGreaterThanOrEqual(2)
    await payload.delete({ collection: 'pages', id: doc.id, overrideAccess: true, context: ctx })
  })
  it('non-admins cannot write site content or read analytics events', async () => {
    const user = { id: 99, role: 'user', collection: 'users' } as never
    await expect(payload.create({ collection: 'pages', overrideAccess: false, user, data: { title: 'x', slug: 'x', locale: 'en', layout: [] } as never })).rejects.toThrow()
    await expect(payload.find({ collection: 'site-events', overrideAccess: false, user })).rejects.toThrow()
  })
})

describe('validation', () => {
  it('slugs are normalised and unique per locale (translations may reuse a slug)', async () => {
    const md = (await import('@/collections/site/seed/lexical')).md
    const p: any = await payload.create({ collection: 'pages', overrideAccess: true, context: ctx, data: { title: 'Über Ünique Page!', slug: '', locale: 'en', layout: [{ blockType: 'richText', content: md('x') }] } as never })
    expect(p.slug).toBe('uber-unique-page')
    await expect(payload.create({ collection: 'pages', overrideAccess: true, context: ctx, data: { title: 'dup', slug: 'pricing', locale: 'en', layout: [{ blockType: 'richText', content: md('x') }] } as never })).rejects.toThrow(/already used/)
    const ta: any = await payload.create({ collection: 'pages', overrideAccess: true, context: ctx, data: { title: 'Pricing (ta)', slug: 'pricing', locale: 'ta', layout: [{ blockType: 'richText', content: md('x') }] } as never })
    expect(ta.translationKey).toBe('pricing')
    await payload.delete({ collection: 'pages', id: ta.id, overrideAccess: true, context: ctx })
    await payload.delete({ collection: 'pages', id: p.id, overrideAccess: true, context: ctx })
  })
  it('redirect paths are normalised; /admin and /api cannot be redirected', async () => {
    const r: any = await payload.create({ collection: 'redirects', overrideAccess: true, context: ctx, data: { from: 'Old-Page/', to: '/pricing' } as never })
    expect(r.from).toBe('/old-page')
    await expect(payload.create({ collection: 'redirects', overrideAccess: true, context: ctx, data: { from: '/admin/x', to: '/' } as never })).rejects.toThrow()
    await expect(payload.create({ collection: 'redirects', overrideAccess: true, context: ctx, data: { from: '/x2', to: 'javascript:alert(1)' } as never })).rejects.toThrow()
  })
  it('link fields reject unsafe hrefs', async () => {
    const md = (await import('@/collections/site/seed/lexical')).md
    await expect(
      payload.create({ collection: 'pages', overrideAccess: true, context: ctx, data: { title: 'bad', slug: 'bad-link', locale: 'en', layout: [{ blockType: 'cta', heading: 'x', primary: { label: 'x', href: 'javascript:alert(1)' } }, { blockType: 'richText', content: md('x') }] } as never }),
    ).rejects.toThrow()
  })
  it('site images require alt text', async () => {
    const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', 'base64')
    await expect(payload.create({ collection: 'site-media', overrideAccess: true, data: {} as never, file: { data: png, mimetype: 'image/png', name: 'a.png', size: png.length } })).rejects.toThrow()
    const ok: any = await payload.create({ collection: 'site-media', overrideAccess: true, data: { alt: 'A dot' } as never, file: { data: png, mimetype: 'image/png', name: 'dot.png', size: png.length } })
    expect(ok.url).toMatch(/dot/)
    await payload.delete({ collection: 'site-media', id: ok.id, overrideAccess: true })
  })
})

describe('first-party analytics endpoint', () => {
  const call = async (body: unknown, ua = 'Mozilla/5.0 (iPhone) Mobile') => {
    const { trackHandler } = await import('@/collections/site/SiteEvents')
    const raw = JSON.stringify(body)
    return trackHandler({ payload, headers: new Headers({ 'user-agent': ua, 'cf-ipcountry': 'IN' }), text: async () => raw } as never)
  }
  it('stores valid events without IP/user id, rejects bad input, drops bots, rate-limits', async () => {
    const sid = 'abcdefgh' + Date.now().toString(36)
    expect((await call({ type: 'pageview', path: '/pricing?utm=x#y', sid, ref: 'https://www.google.com/search?q=x', utm: { source: 'ig' } })).status).toBe(204)
    const ev: any = (await payload.find({ collection: 'site-events', where: { sid: { equals: sid } }, overrideAccess: true })).docs[0]
    expect(ev).toMatchObject({ type: 'pageview', path: '/pricing', referrerHost: 'google.com', device: 'mobile', country: 'IN', utmSource: 'ig' })
    expect(Object.keys(ev)).not.toContain('ip')
    expect((await call({ type: 'evil', path: '/', sid })).status).toBe(400)
    expect((await call({ type: 'pageview', path: 'https://x.com/', sid })).status).toBe(400)
    expect((await call({ type: 'pageview', path: '/', sid: 'x' })).status).toBe(400)
    const botSid = 'botbotbot' + Date.now().toString(36)
    expect((await call({ type: 'pageview', path: '/', sid: botSid }, 'Googlebot/2.1')).status).toBe(204)
    expect(await count('site-events', { sid: { equals: botSid } })).toBe(0)
    const rl = 'ratelimit' + Date.now().toString(36)
    let last = 0
    for (let i = 0; i < 62; i++) last = (await call({ type: 'cta_click', path: '/', label: 'x', sid: rl })).status
    expect(last).toBe(429)
  })
  it('dashboard aggregation computes the sign-up funnel per session', async () => {
    const { aggregate } = await import('@/components/site/admin/aggregate')
    const now = new Date('2026-12-23T12:00:00Z')
    const t = '2026-12-23T10:00:00Z'
    const s = aggregate(
      [
        { type: 'pageview', path: '/', sid: 'a', createdAt: t, device: 'mobile', referrerHost: 'google.com' },
        { type: 'pageview', path: '/pricing', sid: 'a', createdAt: t },
        { type: 'cta_click', path: '/', sid: 'a', label: 'hero_start_free', createdAt: t },
        { type: 'signup_start', path: '/', sid: 'a', createdAt: t },
        { type: 'signup_complete', path: '/sign-up', sid: 'a', createdAt: t },
        { type: 'pageview', path: '/', sid: 'b', createdAt: t },
        { type: 'cta_click', path: '/', sid: 'b', label: 'hero_start_free', createdAt: t },
      ],
      7,
      now,
    )
    expect(s.totals).toEqual({ views: 3, sessions: 2, ctaClicks: 2, signupStarts: 1, signupCompletes: 1 })
    expect(s.funnel.map((f) => f.sessions)).toEqual([2, 2, 1, 1])
    expect(s.topPages[0]).toEqual({ key: '/', n: 2 })
    expect(s.topCtas[0]).toEqual({ key: 'hero_start_free', n: 2 })
    expect(s.days).toHaveLength(7)
    expect(s.days.at(-1)).toEqual({ day: '2026-12-23', views: 3, sessions: 2 })
  })
})

describe('SEO outputs', () => {
  it('metadata: defaults, title template, canonical, hreflang + x-default, OG/Twitter, noindex', async () => {
    const { buildMetadata } = await import('@/components/site/lib/seo')
    const settings = { siteUrl: 'https://vaakya.example', siteName: 'Vaakya' }
    const seo = { titleTemplate: '%s · Vaakya', defaultTitle: 'Default', defaultDescription: 'Desc', robots: { allowIndexing: true } }
    delete process.env.NEXT_PUBLIC_SITE_URL
    const m: any = buildMetadata({ settings, seo }, { title: 'Pricing', path: '/pricing', alternates: [{ locale: 'en', path: '/pricing' }, { locale: 'hi', path: '/hi/pricing' }] })
    expect(m.title.absolute).toBe('Pricing · Vaakya')
    expect(m.description).toBe('Desc')
    expect(m.alternates.canonical).toBe('https://vaakya.example/pricing')
    expect(m.alternates.languages).toEqual({ en: 'https://vaakya.example/pricing', hi: 'https://vaakya.example/hi/pricing', 'x-default': 'https://vaakya.example/pricing' })
    expect(m.openGraph.images[0].url).toBe('https://vaakya.example/site/og-default.png')
    expect(m.twitter.card).toBe('summary_large_image')
    expect(m.robots).toEqual({ index: true, follow: true })
    const n: any = buildMetadata({ settings, seo }, { title: 'X', path: '/x', meta: { title: 'Custom', noindex: true, canonical: '/y' } })
    expect(n.title.absolute).toBe('Custom')
    expect(n.alternates.canonical).toBe('https://vaakya.example/y')
    expect(n.robots.index).toBe(false)
  })
  it('sitemap: published + indexable docs only, with hreflang alternates and ISO dates', async () => {
    const { buildSitemap, buildRobots } = await import('@/components/site/lib/sitemap')
    const md = (await import('@/collections/site/seed/lexical')).md
    await payload.create({ collection: 'pages', overrideAccess: true, context: ctx, draft: true, data: { title: 'Hidden', slug: 'hidden-draft', locale: 'en', _status: 'draft', layout: [{ blockType: 'richText', content: md('x') }] } as never })
    await payload.create({ collection: 'pages', overrideAccess: true, context: ctx, data: { title: 'NoIndex', slug: 'no-index', locale: 'en', _status: 'published', meta: { noindex: true }, layout: [{ blockType: 'richText', content: md('x') }] } as never })
    const sm = await buildSitemap(payload)
    const urls = sm.map((e) => e.url.replace(/^https?:\/\/[^/]+/, ''))
    for (const u of ['/', '/pricing', '/features', '/use-your-own-ai', '/hi', '/languages', '/languages/tamil-captions', '/blog', '/blog/hinglish-tanglish-roman-script', '/changelog', '/legal/privacy', '/use-your-own-ai/groq']) expect(urls).toContain(u)
    expect(urls).not.toContain('/hidden-draft')
    expect(urls).not.toContain('/no-index')
    expect(new Set(urls).size).toBe(urls.length)
    const home = sm.find((e) => e.url.endsWith('/'))!
    expect(Object.keys(home.alternates!.languages!)).toEqual(expect.arrayContaining(['en', 'hi', 'x-default']))
    for (const e of sm) if (e.lastModified) expect(String(e.lastModified)).toMatch(/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/)
    const robots: any = await buildRobots(payload)
    expect(robots.rules[0].disallow).toEqual(expect.arrayContaining(['/admin', '/api/', '/preview']))
    expect(robots.sitemap).toMatch(/\/sitemap\.xml$/)
    await payload.updateGlobal({ slug: 'seo-defaults' as never, context: ctx, overrideAccess: true, data: { robots: { allowIndexing: false } } as never })
    expect(await buildSitemap(payload)).toEqual([])
    expect(((await buildRobots(payload)) as any).rules[0].disallow).toBe('/')
    await payload.updateGlobal({ slug: 'seo-defaults' as never, context: ctx, overrideAccess: true, data: { robots: { allowIndexing: true } } as never })
  })
  it('JSON-LD: SoftwareApplication offers mirror the Plans collection; FAQPage, BreadcrumbList, Article, Organization are well-formed', async () => {
    const ld = await import('@/components/site/lib/jsonld')
    const plans: any[] = (await payload.find({ collection: 'plans', where: { active: { not_equals: false } }, limit: 50, overrideAccess: true })).docs
    const app: any = ld.softwareApplication({ siteUrl: 'https://v.example' }, plans, 'd')
    expect(app['@type']).toBe('SoftwareApplication')
    expect(app.offers).toHaveLength(plans.length)
    const creator = plans.find((p) => p.slug === 'creator')
    expect(app.offers.find((o: any) => o.name === creator.name).price).toBe((creator.priceInrPaise / 100).toFixed(2))
    for (const o of app.offers) expect(o).toMatchObject({ '@type': 'Offer', priceCurrency: 'INR' })
    const faq: any = ld.faqPage([{ question: 'Q?', answer: 'A.' }])
    expect(faq.mainEntity[0]).toEqual({ '@type': 'Question', name: 'Q?', acceptedAnswer: { '@type': 'Answer', text: 'A.' } })
    const bc: any = ld.breadcrumbs('https://v.example', [{ name: 'Home', path: '/' }, { name: 'Blog', path: '/blog' }])
    expect(bc.itemListElement[1]).toEqual({ '@type': 'ListItem', position: 2, name: 'Blog', item: 'https://v.example/blog' })
    const post: any = (await payload.find({ collection: 'posts', limit: 1, depth: 2, overrideAccess: true })).docs[0]
    const art: any = ld.article({ siteUrl: 'https://v.example' }, post, `/blog/${post.slug}`)
    expect(art).toMatchObject({ '@type': 'Article', headline: post.title, author: [{ '@type': 'Person', name: 'Vaakya team' }] })
    expect(art.datePublished).toMatch(/^\d{4}-\d\d-\d\dT/)
    expect(ld.organization({ siteUrl: 'https://v.example' })).toMatchObject({ '@type': 'Organization', url: 'https://v.example/' })
  })
})

describe('helpers', () => {
  it('markdown → lexical converter builds headings, lists, links, bold', async () => {
    const { md } = await import('@/collections/site/seed/lexical')
    const r: any = md('## Title\n\nHello **world** and [link](https://x.y).\n\n- a\n- b\n\n1. one')
    expect(r.root.children.map((c: any) => c.type)).toEqual(['heading', 'paragraph', 'list', 'list'])
    expect(r.root.children[1].children.map((c: any) => c.type)).toEqual(['text', 'text', 'text', 'link', 'text'])
    expect(r.root.children[2].listType).toBe('bullet')
    expect(r.root.children[3].tag).toBe('ol')
  })
  it('iso() and sitePath()', async () => {
    const { iso } = await import('@/components/site/lib/url')
    const { sitePath } = await import('@/collections/site/locales')
    expect(iso('2026-12-23T23:49:05Z')).toBe('2026-12-23T23:49:05Z')
    expect(iso('nope')).toBeUndefined()
    expect(sitePath('home')).toBe('/')
    expect(sitePath('home', 'hi')).toBe('/hi')
    expect(sitePath('pricing', 'ta')).toBe('/ta/pricing')
    expect(sitePath('tamil-captions', 'en', 'languages')).toBe('/languages/tamil-captions')
  })
})
