import type { CollectionConfig } from 'payload'
import { adminOnly, publishedOrAdmin } from './access'
import { PAGE_BLOCKS } from './blocks'
import { localeFields, uniqueSlugPerLocale } from './fields/locale'
import { seoField } from './fields/seo'
import { slugField } from './fields/slug'
import { sitePath } from './locales'
import { pagePaths, revalidateCollection } from './revalidate'
import { previewUrl } from './preview'

const rv = revalidateCollection(pagePaths)

/** Block-based marketing pages (home, pricing, features, use-your-own-ai…). */
export const Pages: CollectionConfig = {
  slug: 'pages',
  admin: {
    group: 'Website',
    useAsTitle: 'title',
    defaultColumns: ['title', 'slug', 'locale', '_status', 'updatedAt'],
    livePreview: { url: ({ data }) => previewUrl(sitePath(String(data?.slug ?? ''), String(data?.locale ?? 'en'))) },
    preview: (doc) => previewUrl(sitePath(String(doc?.slug ?? ''), String(doc?.locale ?? 'en'))),
  },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: { autosave: { interval: 800 }, schedulePublish: true }, maxPerDoc: 50 },
  hooks: { beforeValidate: [uniqueSlugPerLocale('pages')], afterChange: [rv.afterChange], afterDelete: [rv.afterDelete] },
  fields: [
    { name: 'title', type: 'text', required: true },
    slugField('title', { allowNested: true }),
    ...localeFields,
    {
      type: 'tabs',
      tabs: [
        { label: 'Content', fields: [{ name: 'layout', type: 'blocks', blocks: PAGE_BLOCKS, required: true, minRows: 1 }] },
        { label: 'SEO', fields: [seoField, { name: 'breadcrumbLabel', type: 'text' }] },
      ],
    },
  ],
}
