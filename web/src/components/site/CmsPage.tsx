import type { Metadata } from 'next'
import { notFound, permanentRedirect, redirect } from 'next/navigation'
import { sitePath } from '@/collections/site/locales'
import { Breadcrumbs } from './Breadcrumbs'
import { JsonLd } from './JsonLd'
import { faqItems, RenderBlocks } from './blocks/RenderBlocks'
import { findRedirect, getPage, getPlans, getSiteChrome, getTranslations, isDraft, type Doc } from './lib/data'
import { breadcrumbs, faqPage, softwareApplication } from './lib/jsonld'
import { buildMetadata } from './lib/seo'
import { siteOrigin } from './lib/url'

export async function cmsMetadata(slug: string, locale: string): Promise<Metadata> {
  const page = await getPage(slug, locale)
  if (!page) return {}
  const chrome = await getSiteChrome()
  const translations = await getTranslations('pages', page.translationKey)
  return buildMetadata(chrome, {
    title: slug === 'home' ? null : page.title,
    path: sitePath(slug, locale),
    meta: page.meta,
    locale,
    alternates: translations.map((t) => ({ locale: t.locale, path: sitePath(t.slug, t.locale) })),
  })
}

/** Render a block-layout page from the Pages collection (or follow a CMS redirect, or 404). */
export async function CmsPage({ slug, locale, path, after }: { slug: string; locale: string; path: string; after?: React.ReactNode }) {
  const page = await getPage(slug, locale)
  if (!page) {
    const r = await findRedirect(path)
    if (r) (r.statusCode === '307' ? redirect : permanentRedirect)(r.to)
    notFound()
  }
  const preview = await isDraft()
  const { settings, seo } = await getSiteChrome()
  const origin = siteOrigin(settings)
  const blocks: Doc[] = page.layout ?? []
  const faqs = faqItems(blocks)
  const hasPricing = blocks.some((b) => b.blockType === 'pricingTable')
  const isHome = slug === 'home'
  const trail = isHome ? [] : [{ name: 'Home', path: sitePath('home', locale) }, { name: page.breadcrumbLabel || page.title, path: sitePath(slug, locale) }]
  const ld: unknown[] = []
  if (isHome || hasPricing) ld.push(softwareApplication(settings, await getPlans(), page.meta?.description || seo.defaultDescription || ''))
  if (faqs.length) ld.push(faqPage(faqs))
  if (trail.length) ld.push(breadcrumbs(origin, trail))
  const startsWithHero = blocks[0]?.blockType === 'hero'
  return (
    <div lang={locale !== 'en' ? locale : undefined} className={`page page--${slug.replace(/\//g, '-')}`}>
      {trail.length && !startsWithHero ? <Breadcrumbs trail={trail} /> : null}
      {!startsWithHero ? <h1 className="sr-only">{page.title}</h1> : null}
      <RenderBlocks blocks={blocks} preview={preview} signUpPath={settings.signUpPath || '/sign-up'} />
      {after}
      {ld.length ? <JsonLd data={ld} /> : null}
    </div>
  )
}
