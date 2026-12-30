import type { Doc } from './data'
import { absolute, iso, mediaUrl, siteOrigin } from './url'

/* Schema.org builders. Rendered with <JsonLd>. Only facts held in the CMS are emitted. */

export function organization(settings: Doc) {
  const origin = siteOrigin(settings)
  const logo = mediaUrl(settings.logo) || '/site/logo-512.png'
  return {
    '@context': 'https://schema.org',
    '@type': 'Organization',
    '@id': origin + '/#organization',
    name: settings.siteName || 'Vaakya',
    ...(settings.organization?.legalName ? { legalName: settings.organization.legalName } : {}),
    url: origin + '/',
    logo: absolute(origin, logo),
    ...(settings.organization?.email ? { email: settings.organization.email } : {}),
    ...(settings.organization?.sameAs?.length ? { sameAs: settings.organization.sameAs.map((s: Doc) => s.url) } : {}),
  }
}

export function website(settings: Doc) {
  const origin = siteOrigin(settings)
  return { '@context': 'https://schema.org', '@type': 'WebSite', '@id': origin + '/#website', name: settings.siteName || 'Vaakya', url: origin + '/', publisher: { '@id': origin + '/#organization' }, inLanguage: 'en-IN' }
}

export function softwareApplication(settings: Doc, plans: Doc[], description: string) {
  const origin = siteOrigin(settings)
  return {
    '@context': 'https://schema.org',
    '@type': 'SoftwareApplication',
    name: settings.siteName || 'Vaakya',
    applicationCategory: 'MultimediaApplication',
    operatingSystem: 'Web, Android, iOS',
    url: origin + '/',
    description,
    publisher: { '@id': origin + '/#organization' },
    offers: plans
      .filter((p) => typeof p.priceInrPaise === 'number')
      .map((p) => ({
        '@type': 'Offer',
        name: p.name,
        price: (p.priceInrPaise / 100).toFixed(2),
        priceCurrency: 'INR',
        url: origin + '/pricing',
        ...(p.kind === 'subscription' && p.periodDays ? { priceSpecification: { '@type': 'UnitPriceSpecification', price: (p.priceInrPaise / 100).toFixed(2), priceCurrency: 'INR', billingDuration: `P${p.periodDays}D`, valueAddedTaxIncluded: true } } : {}),
      })),
  }
}

export function faqPage(items: { question: string; answer: string }[]) {
  return {
    '@context': 'https://schema.org',
    '@type': 'FAQPage',
    mainEntity: items.map((i) => ({ '@type': 'Question', name: i.question, acceptedAnswer: { '@type': 'Answer', text: i.answer } })),
  }
}

export function breadcrumbs(origin: string, trail: { name: string; path: string }[]) {
  return {
    '@context': 'https://schema.org',
    '@type': 'BreadcrumbList',
    itemListElement: trail.map((t, i) => ({ '@type': 'ListItem', position: i + 1, name: t.name, item: absolute(origin, t.path) })),
  }
}

export function article(settings: Doc, post: Doc, path: string) {
  const origin = siteOrigin(settings)
  const img = mediaUrl(post.heroImage) || mediaUrl(post.meta?.image)
  return {
    '@context': 'https://schema.org',
    '@type': 'Article',
    headline: post.title,
    description: post.excerpt,
    datePublished: iso(post.publishedAt),
    dateModified: iso(post.updatedAt),
    mainEntityOfPage: absolute(origin, path),
    ...(img ? { image: [absolute(origin, img)] } : {}),
    author: (post.authors ?? []).filter((a: unknown) => typeof a === 'object').map((a: Doc) => ({ '@type': 'Person', name: a.name, ...(a.sameAs?.length ? { sameAs: a.sameAs.map((s: Doc) => s.url) } : {}) })),
    publisher: { '@id': origin + '/#organization' },
  }
}
