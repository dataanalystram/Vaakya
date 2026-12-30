import type { CollectionConfig } from 'payload'
import { adminOnly, anyone } from './access'
import { revalidate } from './revalidate'

export const Redirects: CollectionConfig = {
  slug: 'redirects',
  admin: { group: 'Website', useAsTitle: 'from', defaultColumns: ['from', 'to', 'statusCode', 'active'] },
  access: { read: anyone, create: adminOnly, update: adminOnly, delete: adminOnly },
  hooks: { afterChange: [async ({ doc, req }) => { if (!req.context?.disableRevalidate) await revalidate([doc.from]); return doc }] },
  fields: [
    {
      name: 'from',
      type: 'text',
      required: true,
      unique: true,
      index: true,
      admin: { description: 'Old path, e.g. /old-pricing (no domain, no query)' },
      hooks: { beforeValidate: [({ value }) => (typeof value === 'string' ? '/' + value.trim().replace(/^\/+/, '').replace(/\/+$/, '').toLowerCase() : value)] },
      validate: (v: unknown) => (typeof v === 'string' && /^\/[a-z0-9\-/._~%]*$/.test(v) && !v.startsWith('/admin') && !v.startsWith('/api')) || 'Site path like /old-page (not /admin or /api)',
    },
    { name: 'to', type: 'text', required: true, validate: (v: unknown) => (typeof v === 'string' && /^(\/|https?:\/\/)/.test(v)) || 'Path or https:// URL' },
    { name: 'statusCode', type: 'select', defaultValue: '308', options: [{ label: '308 Permanent', value: '308' }, { label: '307 Temporary', value: '307' }] },
    { name: 'active', type: 'checkbox', defaultValue: true },
  ],
}
