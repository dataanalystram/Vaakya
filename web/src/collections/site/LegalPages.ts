import type { CollectionConfig } from 'payload'
import { adminOnly, publishedOrAdmin } from './access'
import { seoField } from './fields/seo'
import { slugField } from './fields/slug'
import { revalidateCollection } from './revalidate'
import { previewUrl } from './preview'

const rv = revalidateCollection((d) => [`/legal/${d.slug}`])

export const LegalPages: CollectionConfig = {
  slug: 'legal-pages',
  labels: { singular: 'Legal page', plural: 'Legal pages' },
  admin: {
    group: 'Website',
    useAsTitle: 'title',
    defaultColumns: ['title', 'slug', 'effectiveDate', '_status'],
    livePreview: { url: ({ data }) => previewUrl(`/legal/${data?.slug ?? ''}`) },
    description: 'Privacy (DPDP Act 2023 + GDPR), terms, refunds, cookies. Have counsel review before launch.',
  },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: true, maxPerDoc: 50 },
  hooks: { afterChange: [rv.afterChange], afterDelete: [rv.afterDelete] },
  fields: [
    { name: 'title', type: 'text', required: true },
    slugField('title', { unique: true }),
    { name: 'summary', type: 'textarea', admin: { description: 'Plain-language summary shown above the full text' } },
    { name: 'effectiveDate', type: 'date', required: true },
    { name: 'content', type: 'richText', required: true },
    seoField,
  ],
}
