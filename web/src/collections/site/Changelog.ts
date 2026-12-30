import type { CollectionConfig } from 'payload'
import { adminOnly, publishedOrAdmin } from './access'
import { revalidateCollection } from './revalidate'

const rv = revalidateCollection(() => ['/changelog'])

export const Changelog: CollectionConfig = {
  slug: 'changelog',
  labels: { singular: 'Changelog entry', plural: 'Changelog' },
  admin: { group: 'Website', useAsTitle: 'title', defaultColumns: ['version', 'title', 'date', '_status'] },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: true, maxPerDoc: 20 },
  defaultSort: '-date',
  hooks: { afterChange: [rv.afterChange], afterDelete: [rv.afterDelete] },
  fields: [
    { name: 'title', type: 'text', required: true },
    { name: 'version', type: 'text', required: true, admin: { description: 'e.g. 0.3.0' } },
    { name: 'date', type: 'date', required: true, index: true },
    { name: 'tags', type: 'select', hasMany: true, options: ['new', 'improved', 'fixed', 'security'] },
    { name: 'summary', type: 'textarea', required: true },
    { name: 'body', type: 'richText' },
  ],
}
