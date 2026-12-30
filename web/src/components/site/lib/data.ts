import config from '@payload-config'
import { draftMode } from 'next/headers'
import { getPayload, type Where } from 'payload'
import { cache } from 'react'
import { DEFAULT_LOCALE } from '@/collections/site/locales'

export const payloadClient = cache(async () => getPayload({ config: await config }))

export const isDraft = cache(async () => {
  try {
    return (await draftMode()).isEnabled
  } catch {
    return false
  }
})

/* eslint-disable @typescript-eslint/no-explicit-any */
export type Doc = Record<string, any>

async function findOne(collection: string, where: Where, depth = 2): Promise<Doc | null> {
  const payload = await payloadClient()
  const draft = await isDraft()
  const res = await payload.find({ collection: collection as never, where, depth, limit: 1, draft, overrideAccess: draft, pagination: false })
  return (res.docs[0] as Doc) ?? null
}

export const getGlobal = cache(async (slug: string, depth = 1): Promise<Doc> => {
  const payload = await payloadClient()
  const draft = await isDraft()
  try {
    return (await payload.findGlobal({ slug: slug as never, depth, draft, overrideAccess: draft })) as Doc
  } catch {
    return {}
  }
})

export const getSiteChrome = cache(async () => {
  const [settings, seo, header, footer, announcement] = await Promise.all([
    getGlobal('site-settings'),
    getGlobal('seo-defaults'),
    getGlobal('site-header'),
    getGlobal('site-footer'),
    getGlobal('announcement-bar'),
  ])
  return { settings, seo, header, footer, announcement }
})

export const getPage = cache(async (slug: string, locale: string = DEFAULT_LOCALE) =>
  findOne('pages', { and: [{ slug: { equals: slug } }, { locale: { equals: locale } }] }),
)

export const getBySlug = cache(async (collection: string, slug: string, depth = 2) => findOne(collection, { slug: { equals: slug } }, depth))

export const getLanguagePage = cache(async (slug: string, locale: string = DEFAULT_LOCALE) =>
  findOne('language-pages', { and: [{ slug: { equals: slug } }, { locale: { equals: locale } }] }),
)

export async function list(collection: string, opts: { where?: Where; sort?: string; limit?: number; depth?: number; select?: Record<string, true> } = {}): Promise<Doc[]> {
  const payload = await payloadClient()
  const draft = await isDraft()
  const res = await payload.find({
    collection: collection as never,
    where: opts.where,
    sort: opts.sort,
    limit: opts.limit ?? 100,
    depth: opts.depth ?? 1,
    draft,
    overrideAccess: draft,
    pagination: false,
    ...(opts.select ? { select: opts.select as never } : {}),
  })
  return res.docs as Doc[]
}

/** Published translations of a document (same translationKey), for hreflang. */
export async function getTranslations(collection: string, key?: string | null): Promise<Doc[]> {
  if (!key) return []
  const payload = await payloadClient()
  const res = await payload.find({ collection: collection as never, where: { translationKey: { equals: key }, _status: { equals: 'published' } }, depth: 0, limit: 20, pagination: false, select: { slug: true, locale: true } as never })
  return res.docs as Doc[]
}

export const getPlans = cache(async () => {
  const payload = await payloadClient()
  const res = await payload.find({ collection: 'plans', where: { active: { not_equals: false } }, sort: 'sort', limit: 50, depth: 0, pagination: false })
  return res.docs as Doc[]
})

export async function findRedirect(path: string): Promise<Doc | null> {
  const payload = await payloadClient()
  const res = await payload.find({ collection: 'redirects', where: { and: [{ from: { equals: path.toLowerCase().replace(/\/+$/, '') || '/' } }, { active: { equals: true } }] }, limit: 1, depth: 0 })
  return (res.docs[0] as Doc) ?? null
}
