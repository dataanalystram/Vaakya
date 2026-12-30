import type { CollectionConfig } from 'payload'
import { adminOnly, publishedOrAdmin } from './access'
import { localeFields, uniqueSlugPerLocale } from './fields/locale'
import { seoField } from './fields/seo'
import { slugField } from './fields/slug'
import { sitePath } from './locales'
import { revalidateCollection } from './revalidate'
import { previewUrl } from './preview'

const rv = revalidateCollection((d) => ['/languages', sitePath(String(d.slug), String(d.locale ?? 'en'), 'languages')])

/** Programmatic SEO: one page per language/script combination ("Tamil captions", "Hinglish subtitles"…). */
export const LanguagePages: CollectionConfig = {
  slug: 'language-pages',
  labels: { singular: 'Language page', plural: 'Language pages' },
  admin: {
    group: 'Website',
    useAsTitle: 'headline',
    defaultColumns: ['headline', 'language', 'mode', 'slug', '_status'],
    livePreview: { url: ({ data }) => previewUrl(sitePath(String(data?.slug ?? ''), String(data?.locale ?? 'en'), 'languages')) },
  },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: { autosave: { interval: 800 } }, maxPerDoc: 20 },
  hooks: { beforeValidate: [uniqueSlugPerLocale('language-pages')], afterChange: [rv.afterChange], afterDelete: [rv.afterDelete] },
  fields: [
    { name: 'headline', type: 'text', required: true, admin: { description: 'H1, e.g. "Tamil captions, in Tamil script or Tanglish"' } },
    slugField('headline'),
    ...localeFields,
    {
      type: 'row',
      fields: [
        { name: 'language', type: 'text', required: true },
        { name: 'nativeName', type: 'text' },
        { name: 'iso', type: 'text', required: true, admin: { description: 'ISO 639-1/3 code' } },
        { name: 'script', type: 'text', admin: { description: 'e.g. Devanagari' } },
      ],
    },
    { name: 'mode', type: 'select', required: true, defaultValue: 'both', options: [{ label: 'Native script', value: 'native' }, { label: 'Roman (e.g. Hinglish)', value: 'roman' }, { label: 'Both', value: 'both' }] },
    { name: 'intro', type: 'textarea', required: true },
    {
      name: 'samples',
      type: 'array',
      admin: { description: 'Example caption lines' },
      fields: [{ name: 'native', type: 'text', required: true }, { name: 'roman', type: 'text' }, { name: 'english', type: 'text' }],
    },
    { name: 'useCases', type: 'array', fields: [{ name: 'title', type: 'text', required: true }, { name: 'body', type: 'textarea', required: true }] },
    {
      name: 'quality',
      type: 'group',
      admin: { description: 'Honest status. Only measured numbers, with their source.' },
      fields: [
        { name: 'statement', type: 'textarea', admin: { description: 'Plain-language status shown on the page' } },
        { name: 'source', type: 'text' },
      ],
    },
    { name: 'faqs', type: 'array', fields: [{ name: 'question', type: 'text', required: true }, { name: 'answer', type: 'textarea', required: true }] },
    { name: 'related', type: 'relationship', relationTo: 'language-pages', hasMany: true },
    seoField,
  ],
}
