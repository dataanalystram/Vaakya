import type { CollectionBeforeValidateHook, Field } from 'payload'
import { DEFAULT_LOCALE, SITE_LOCALES } from '../locales'

/** Per-document language + a key shared by translations of the same page (drives hreflang). */
export const localeFields: Field[] = [
  {
    name: 'locale',
    type: 'select',
    required: true,
    defaultValue: DEFAULT_LOCALE,
    index: true,
    options: SITE_LOCALES.map((l) => ({ label: l.label, value: l.code })),
    admin: { position: 'sidebar', description: 'Language of this document. Non-English pages live under /<code>/…' },
  },
  {
    name: 'translationKey',
    type: 'text',
    index: true,
    admin: { position: 'sidebar', description: 'Same value on every translation of this page (e.g. "home"). Drives hreflang.' },
  },
]

/** slug must be unique within a locale (translations may reuse the English slug). */
export const uniqueSlugPerLocale =
  (collection: string): CollectionBeforeValidateHook =>
  async ({ data, req, originalDoc }) => {
    if (!data?.slug) return data
    const locale = data.locale ?? originalDoc?.locale ?? DEFAULT_LOCALE
    const id = originalDoc?.id
    const found = await req.payload.find({
      collection: collection as never,
      where: { and: [{ slug: { equals: data.slug } }, { locale: { equals: locale } }, ...(id ? [{ id: { not_equals: id } }] : [])] },
      limit: 1,
      depth: 0,
      draft: true,
      overrideAccess: true,
      req,
    })
    if (found.docs.length) throw new Error(`Slug "${data.slug}" is already used in locale "${locale}"`)
    if (!data.translationKey && !originalDoc?.translationKey) data.translationKey = data.slug
    return data
  }
