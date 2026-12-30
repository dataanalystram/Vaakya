import type { CollectionConfig } from 'payload'
import { adminOnly, anyone, publishedOrAdmin } from './access'
import { seoField } from './fields/seo'
import { slugField } from './fields/slug'
import { revalidateCollection } from './revalidate'
import { previewUrl } from './preview'

const rv = revalidateCollection((d) => ['/blog', `/blog/${d.slug}`])

export const Posts: CollectionConfig = {
  slug: 'posts',
  admin: {
    group: 'Website',
    useAsTitle: 'title',
    defaultColumns: ['title', 'publishedAt', '_status'],
    livePreview: { url: ({ data }) => previewUrl(`/blog/${data?.slug ?? ''}`) },
    preview: (doc) => previewUrl(`/blog/${doc?.slug ?? ''}`),
  },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: { autosave: { interval: 800 }, schedulePublish: true }, maxPerDoc: 30 },
  defaultSort: '-publishedAt',
  hooks: {
    beforeChange: [({ data }) => ({ ...data, publishedAt: data.publishedAt || (data._status === 'published' ? new Date().toISOString() : data.publishedAt) })],
    afterChange: [rv.afterChange],
    afterDelete: [rv.afterDelete],
  },
  fields: [
    { name: 'title', type: 'text', required: true },
    slugField('title', { unique: true }),
    { name: 'excerpt', type: 'textarea', required: true, maxLength: 300 },
    { name: 'heroImage', type: 'upload', relationTo: 'site-media' },
    { name: 'content', type: 'richText', required: true },
    { name: 'categories', type: 'relationship', relationTo: 'categories', hasMany: true, admin: { position: 'sidebar' } },
    { name: 'authors', type: 'relationship', relationTo: 'authors', hasMany: true, admin: { position: 'sidebar' } },
    { name: 'publishedAt', type: 'date', index: true, admin: { position: 'sidebar', date: { pickerAppearance: 'dayAndTime' } } },
    seoField,
  ],
}

export const Categories: CollectionConfig = {
  slug: 'categories',
  admin: { group: 'Website', useAsTitle: 'title' },
  access: { read: anyone, create: adminOnly, update: adminOnly, delete: adminOnly },
  hooks: { afterChange: [revalidateCollection((d) => ['/blog', `/blog/category/${d.slug}`]).afterChange] },
  fields: [{ name: 'title', type: 'text', required: true }, slugField('title', { unique: true }), { name: 'description', type: 'textarea' }],
}

export const Authors: CollectionConfig = {
  slug: 'authors',
  admin: { group: 'Website', useAsTitle: 'name' },
  access: { read: anyone, create: adminOnly, update: adminOnly, delete: adminOnly },
  fields: [
    { name: 'name', type: 'text', required: true },
    slugField('name', { unique: true }),
    { name: 'role', type: 'text' },
    { name: 'bio', type: 'textarea' },
    { name: 'avatar', type: 'upload', relationTo: 'site-media' },
    { name: 'sameAs', type: 'array', fields: [{ name: 'url', type: 'text', required: true }], admin: { description: 'Profile links (used in Article structured data)' } },
  ],
}
