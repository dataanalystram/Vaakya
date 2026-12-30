import type { Metadata } from 'next'
import { SITE_LOCALES } from '@/collections/site/locales'
import { absolute, iso, mediaUrl, siteOrigin } from './url'
import type { Doc } from './data'

export type SeoInput = {
  title?: string | null
  description?: string | null
  path: string
  meta?: Doc | null
  image?: unknown
  type?: 'website' | 'article'
  publishedTime?: string | null
  alternates?: { locale: string; path: string }[]
  locale?: string
}

/** Per-page metadata with fallbacks from the SEO defaults global (title template, description, OG image, robots). */
export function buildMetadata(chrome: { settings: Doc; seo: Doc }, input: SeoInput): Metadata {
  const { settings, seo } = chrome
  const origin = siteOrigin(settings)
  const meta = input.meta ?? {}
  const title = meta.title || input.title || seo.defaultTitle || settings.siteName || 'Vaakya'
  const description = meta.description || input.description || seo.defaultDescription || ''
  const canonical = meta.canonical ? absolute(origin, meta.canonical) : absolute(origin, input.path)
  const img = mediaUrl(meta.image) || mediaUrl(input.image) || mediaUrl(seo.ogImage) || '/site/og-default.png'
  const indexAllowed = seo?.robots?.allowIndexing !== false && !meta.noindex
  const languages: Record<string, string> = {}
  if (input.alternates && input.alternates.length > 1) {
    for (const a of input.alternates) {
      const l = SITE_LOCALES.find((x) => x.code === a.locale)
      if (l) languages[l.hreflang] = absolute(origin, a.path)
    }
    const en = input.alternates.find((a) => a.locale === 'en')
    if (en) languages['x-default'] = absolute(origin, en.path)
  }
  const useTemplate = !meta.title && input.title && input.path !== '/'
  return {
    metadataBase: new URL(origin),
    title: useTemplate && seo.titleTemplate ? { absolute: String(seo.titleTemplate).replace('%s', String(title)) } : { absolute: String(title) },
    description,
    alternates: { canonical, ...(Object.keys(languages).length ? { languages } : {}) },
    robots: indexAllowed ? { index: true, follow: true } : { index: false, follow: false },
    openGraph: {
      type: input.type ?? 'website',
      url: canonical,
      title: String(title),
      description,
      siteName: settings.siteName || 'Vaakya',
      locale: input.locale === 'en' || !input.locale ? 'en_IN' : `${input.locale}_IN`,
      images: [{ url: absolute(origin, img), width: 1200, height: 630, alt: String(title) }],
      ...(input.publishedTime ? { publishedTime: iso(input.publishedTime) } : {}),
    },
    twitter: { card: 'summary_large_image', title: String(title), description, images: [absolute(origin, img)], ...(seo.twitterHandle ? { site: seo.twitterHandle } : {}) },
    ...(seo.keywords ? { keywords: String(seo.keywords) } : {}),
  }
}
