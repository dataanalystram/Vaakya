import type { Payload } from 'payload'
import { ALL_LANGS as LANGS, faqsFor, qualityStatement } from './languages'
import { LEGAL } from './legal'
import { md } from './lexical'
import { BYOK, CHANGELOG, FEATURES, HOME, HOME_HI, POSTS, PRICING } from './pages'
import { PROVIDERS } from './providers'

/* eslint-disable @typescript-eslint/no-explicit-any */
const ctx = { disableRevalidate: true }

async function upsert(payload: Payload, collection: string, where: any, data: any, opts: { draft?: boolean } = {}) {
  const found = await payload.find({ collection: collection as never, where, limit: 1, depth: 0, draft: true, overrideAccess: true, context: ctx })
  const status = opts.draft ? 'draft' : 'published'
  const body = { ...data, ...(opts.draft === undefined ? {} : { _status: status }) }
  const p = payload as any // collection slug is dynamic here; types are checked per collection elsewhere
  if (found.docs[0]) return p.update({ collection, id: (found.docs[0] as any).id, data: body, overrideAccess: true, context: ctx, depth: 0 })
  return p.create({ collection, data: body, overrideAccess: true, context: ctx, depth: 0 })
}

const pub = { draft: false }

/** Idempotent: re-running updates the starter content in place. Returns counts per collection. */
export async function seedSite(payload: Payload): Promise<Record<string, number>> {
  const n: Record<string, number> = {}
  const bump = (k: string) => (n[k] = (n[k] ?? 0) + 1)

  await payload.updateGlobal({ slug: 'site-settings' as never, context: ctx, overrideAccess: true, data: { siteName: 'Vaakya', siteUrl: 'https://vaakya.pages.dev', signUpPath: '/sign-up', organization: { country: 'IN' }, analytics: { firstParty: true }, cache: { revalidateSeconds: 3600 } } as never })
  await payload.updateGlobal({
    slug: 'seo-defaults' as never,
    context: ctx,
    overrideAccess: true,
    data: {
      titleTemplate: '%s · Vaakya',
      defaultTitle: 'Vaakya — captions for every Indian language',
      defaultDescription: 'Auto-captions in 15 Indian languages — native script, Roman script, or both. Styles, Auto Trim and 1080p exports with no watermark, free every month.',
      keywords: 'Hindi captions, Hinglish subtitles, Tamil captions, auto captions, subtitle generator, Indian languages, reels captions',
      robots: { allowIndexing: true },
    } as never,
  })
  await payload.updateGlobal({
    slug: 'site-header' as never,
    context: ctx,
    overrideAccess: true,
    data: {
      _status: 'published',
      nav: [
        { label: 'Features', href: '/features', trackAs: 'nav_features' },
        { label: 'Languages', href: '/languages', trackAs: 'nav_languages' },
        { label: 'Pricing', href: '/pricing', trackAs: 'nav_pricing' },
        { label: 'Use your own AI', href: '/use-your-own-ai', trackAs: 'nav_byok' },
        { label: 'Blog', href: '/blog', trackAs: 'nav_blog' },
      ],
      signIn: { label: 'Sign in', href: '/sign-in', trackAs: 'nav_sign_in' },
      cta: { label: 'Start free', href: '/sign-up', trackAs: 'nav_start_free' },
    } as never,
  })
  await payload.updateGlobal({
    slug: 'site-footer' as never,
    context: ctx,
    overrideAccess: true,
    data: {
      _status: 'published',
      tagline: 'Captions for every Indian language — native script, Roman script, or both.',
      columns: [
        { title: 'Product', links: [{ label: 'Features', href: '/features' }, { label: 'Pricing', href: '/pricing' }, { label: 'Use your own AI', href: '/use-your-own-ai' }, { label: 'Changelog', href: '/changelog' }] },
        { title: 'Languages', links: [{ label: 'Hindi captions', href: '/languages/hindi-captions' }, { label: 'Hinglish subtitles', href: '/languages/hinglish-subtitles' }, { label: 'Tamil captions', href: '/languages/tamil-captions' }, { label: 'Telugu captions', href: '/languages/telugu-captions' }, { label: 'All languages', href: '/languages' }] },
        { title: 'Resources', links: [{ label: 'Blog', href: '/blog' }, { label: 'हिन्दी', href: '/hi' }, { label: 'Sign in', href: '/sign-in' }] },
        { title: 'Legal', links: [{ label: 'Privacy', href: '/legal/privacy' }, { label: 'Terms', href: '/legal/terms' }, { label: 'Refunds', href: '/legal/refunds' }, { label: 'Cookies', href: '/legal/cookies' }] },
      ],
      legalLine: '© {year} Vaakya. Made in India.',
    } as never,
  })
  await payload.updateGlobal({
    slug: 'announcement-bar' as never,
    context: ctx,
    overrideAccess: true,
    data: { _status: 'published', enabled: true, message: 'New: use Vaakya free with your own AI key.', link: { label: 'See how', href: '/use-your-own-ai', trackAs: 'announce_byok' }, dismissible: true, campaignId: 'byok-2026-12' } as never,
  })
  n.globals = 5

  for (const p of [HOME, PRICING, FEATURES, BYOK, HOME_HI]) {
    const locale = (p as any).locale ?? 'en'
    await upsert(payload, 'pages', { and: [{ slug: { equals: p.slug } }, { locale: { equals: locale } }] }, { ...p, locale }, pub)
    bump('pages')
  }

  const langIds: Record<string, string | number> = {}
  for (const l of LANGS) {
    const doc: any = await upsert(
      payload,
      'language-pages',
      { and: [{ slug: { equals: l.slug } }, { locale: { equals: 'en' } }] },
      { headline: l.headline, slug: l.slug, locale: 'en', translationKey: l.slug, language: l.language, nativeName: l.nativeName, iso: l.iso, script: l.script, mode: l.mode, intro: l.intro, samples: l.samples.map((x) => ({ native: x.native, roman: x.roman || undefined, english: x.english })), quality: qualityStatement(l), faqs: faqsFor(l), useCases: [
        { title: 'Reels and shorts', body: `Big, punchy ${l.language} captions timed word by word, ready for vertical video.` },
        { title: 'Lessons and talks', body: l.world ? `Calm, readable lines for longer videos and classes — for creators in ${l.world.countries}.` : 'Calm, readable lines with sensible reading speed for longer videos and classes.' },
        { title: 'Subtitle files', body: 'SRT and VTT for YouTube and other platforms — on the free plan too.' },
      ], meta: { description: l.intro.slice(0, 190) } },
      pub,
    )
    langIds[l.slug] = doc.id
    bump('language-pages')
  }
  for (const l of LANGS) {
    const related = l.related.map((s) => langIds[s]).filter(Boolean)
    await payload.update({ collection: 'language-pages' as never, id: langIds[l.slug], data: { related } as never, overrideAccess: true, context: ctx })
  }

  for (const p of PROVIDERS) {
    const { steps, ...rest } = p as any
    await upsert(payload, 'ai-providers', { slug: { equals: p.slug } }, { ...rest, steps: steps.map((text: string) => ({ text })), factsCheckedOn: rest.needsReview ? undefined : '2026-12-23T00:00:00.000Z' }, pub)
    bump('ai-providers')
  }

  for (const l of LEGAL) {
    await upsert(payload, 'legal-pages', { slug: { equals: l.slug } }, { title: l.title, slug: l.slug, summary: l.summary, effectiveDate: l.effectiveDate, content: md(l.body) }, pub)
    bump('legal-pages')
  }

  const cats: Record<string, unknown> = {}
  for (const c of [
    { title: 'Languages', slug: 'languages', description: 'Indian languages, scripts and how captions should handle them.' },
    { title: 'Engineering', slug: 'engineering', description: 'How Vaakya is built and measured.' },
    { title: 'Product', slug: 'product', description: 'Releases, features and how to use them.' },
  ]) {
    const d: any = await upsert(payload, 'categories', { slug: { equals: c.slug } }, c)
    cats[c.slug] = d.id
    bump('categories')
  }
  const author: any = await upsert(payload, 'authors', { slug: { equals: 'vaakya-team' } }, { name: 'Vaakya team', slug: 'vaakya-team', role: 'Product & engineering', bio: 'The people building Vaakya.' })
  bump('authors')
  for (const p of POSTS) {
    const { category, ...rest } = p
    await upsert(payload, 'posts', { slug: { equals: p.slug } }, { ...rest, categories: [cats[category]], authors: [author.id] }, pub)
    bump('posts')
  }

  for (const c of CHANGELOG) {
    await upsert(payload, 'changelog', { version: { equals: c.version } }, c, pub)
    bump('changelog')
  }

  // /plans belongs to the app (signed-in plan picker; signed-out visitors get a 308 to /pricing from the
  // page itself), so a CMS redirect there would shadow it — drop one left by an older seed.
  await payload.delete({ collection: 'redirects', where: { from: { equals: '/plans' } }, overrideAccess: true })
  for (const r of [
    { from: '/byok', to: '/use-your-own-ai', statusCode: '308' },
    { from: '/hinglish', to: '/languages/hinglish-subtitles', statusCode: '308' },
    { from: '/privacy', to: '/legal/privacy', statusCode: '308' },
    { from: '/terms', to: '/legal/terms', statusCode: '308' },
  ]) {
    await upsert(payload, 'redirects', { from: { equals: r.from } }, { ...r, active: true })
    bump('redirects')
  }
  return n
}
