import type { MetadataRoute } from 'next'
import type { Payload } from 'payload'
import { SITE_LOCALES, sitePath } from '@/collections/site/locales'
import { iso, siteOrigin } from './url'

type D = Record<string, any> // eslint-disable-line @typescript-eslint/no-explicit-any

async function published(payload: Payload, collection: string, select: Record<string, true>): Promise<D[]> {
  const res = await payload.find({ collection: collection as never, where: { _status: { equals: 'published' } }, limit: 5000, depth: 0, pagination: false, select: select as never })
  return res.docs as D[]
}

/** Sitemap generated from the CMS: published, indexable documents only, with hreflang alternates. */
export async function buildSitemap(payload: Payload): Promise<MetadataRoute.Sitemap> {
  const settings = (await payload.findGlobal({ slug: 'site-settings' as never, depth: 0 })) as D
  const seo = (await payload.findGlobal({ slug: 'seo-defaults' as never, depth: 0 })) as D
  if (seo?.robots?.allowIndexing === false) return []
  const origin = siteOrigin(settings)
  const out: MetadataRoute.Sitemap = []
  const abs = (p: string) => origin + (p === '/' ? '/' : p)
  const add = (path: string, updatedAt?: string, priority = 0.6, languages?: Record<string, string>) =>
    out.push({ url: abs(path), lastModified: iso(updatedAt), changeFrequency: 'weekly', priority, ...(languages ? { alternates: { languages } } : {}) })

  const alternates = (docs: D[], doc: D, base = '') => {
    if (!doc.translationKey) return undefined
    const sibs = docs.filter((x) => x.translationKey === doc.translationKey)
    if (sibs.length < 2) return undefined
    const langs: Record<string, string> = {}
    for (const s of sibs) {
      const l = SITE_LOCALES.find((x) => x.code === s.locale)
      if (l) langs[l.hreflang] = abs(sitePath(s.slug, s.locale, base))
    }
    const en = sibs.find((x) => x.locale === 'en')
    if (en) langs['x-default'] = abs(sitePath(en.slug, 'en', base))
    return langs
  }

  const pages = (await published(payload, 'pages', { slug: true, locale: true, translationKey: true, updatedAt: true, meta: true })).filter((p) => !p.meta?.noindex)
  for (const p of pages) add(sitePath(p.slug, p.locale), p.updatedAt, p.slug === 'home' ? 1 : 0.8, alternates(pages, p))

  const langs = (await published(payload, 'language-pages', { slug: true, locale: true, translationKey: true, updatedAt: true, meta: true })).filter((p) => !p.meta?.noindex)
  if (langs.length) add('/languages', undefined, 0.7)
  for (const p of langs) add(sitePath(p.slug, p.locale, 'languages'), p.updatedAt, 0.7, alternates(langs, p, 'languages'))

  const posts = (await published(payload, 'posts', { slug: true, updatedAt: true, meta: true })).filter((p) => !p.meta?.noindex)
  if (posts.length) add('/blog', undefined, 0.6)
  for (const p of posts) add(`/blog/${p.slug}`, p.updatedAt, 0.6)
  const cats = await payload.find({ collection: 'categories' as never, limit: 500, depth: 0, pagination: false })
  for (const c of cats.docs as D[]) add(`/blog/category/${c.slug}`, c.updatedAt, 0.4)

  const logs = await published(payload, 'changelog', { updatedAt: true })
  if (logs.length) add('/changelog', logs.map((l) => l.updatedAt).sort().pop(), 0.5)

  for (const p of (await published(payload, 'legal-pages', { slug: true, updatedAt: true, meta: true })).filter((p) => !p.meta?.noindex)) add(`/legal/${p.slug}`, p.updatedAt, 0.3)
  for (const p of (await published(payload, 'ai-providers', { slug: true, updatedAt: true, meta: true })).filter((p) => !p.meta?.noindex)) add(`/use-your-own-ai/${p.slug}`, p.updatedAt, 0.6)

  const seen = new Set<string>()
  return out.filter((e) => (seen.has(e.url) ? false : (seen.add(e.url), true)))
}

export async function buildRobots(payload: Payload): Promise<MetadataRoute.Robots> {
  const settings = (await payload.findGlobal({ slug: 'site-settings' as never, depth: 0 })) as D
  const seo = (await payload.findGlobal({ slug: 'seo-defaults' as never, depth: 0 })) as D
  const origin = siteOrigin(settings)
  if (seo?.robots?.allowIndexing === false) return { rules: [{ userAgent: '*', disallow: '/' }] }
  const extra: string[] = (seo?.robots?.extraDisallow ?? []).map((x: D) => x.path).filter(Boolean)
  return {
    rules: [{ userAgent: '*', allow: '/', disallow: ['/admin', '/api/', '/preview', '/exit-preview', ...extra] }],
    sitemap: `${origin}/sitemap.xml`,
    host: origin,
  }
}
