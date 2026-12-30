import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * Fixed-window counters for auth rate limits (per IP and per email, per action). Stored in the DB so
 * limits hold across Worker isolates. Keys contain only hashes, never raw IPs or emails.
 */
export const RateLimits: CollectionConfig = {
  slug: 'rate-limits',
  admin: { defaultColumns: ['key', 'count', 'windowStart'], group: 'People', hidden: ({ user }) => user?.role !== 'admin' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'key', type: 'text', required: true, unique: true, index: true },
    { name: 'count', type: 'number', required: true, defaultValue: 0 },
    { name: 'windowStart', type: 'date', required: true },
  ],
}
