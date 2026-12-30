import type { CollectionConfig } from 'payload'
import { isAdmin, selfOrAdmin } from '../lib/access'

/**
 * Append-only minutes ledger (one shared pool for captions + Auto Trim — "minutes, not credits").
 * Grants are positive, usage negative. Balance = grants not yet expired minus the usage they covered
 * (computed FIFO in lib/minutes.ts). `idempotencyKey` is unique so replayed webhooks and re-synced
 * engine jobs can never double-count. Users see minutes only; this collection is admin-facing.
 */
export const UsageLedger: CollectionConfig = {
  slug: 'usage-ledger',
  labels: { singular: 'Minutes entry', plural: 'Minutes ledger' },
  admin: { defaultColumns: ['user', 'deltaSeconds', 'reason', 'source', 'createdAt'], group: 'Billing' },
  access: { read: selfOrAdmin('user'), create: isAdmin, update: () => false, delete: () => false },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'deltaSeconds', type: 'number', required: true },
    {
      name: 'pool',
      type: 'select',
      options: ['minutes', 'cloud-export', 'byok'],
      defaultValue: 'minutes',
      index: true,
      admin: { description: 'minutes = captions+trim pool · cloud-export = server export cap · byok = fair-use meter for own-key jobs' },
    },
    { name: 'reason', type: 'select', required: true, options: ['grant', 'usage', 'topup', 'adjustment'] },
    {
      name: 'source',
      type: 'select',
      options: ['plan', 'free-monthly', 'topup', 'captions', 'trim', 'captions+trim', 'admin', 'export', 'byok'],
      admin: { description: 'What the minutes came from / were used for (analytics only).' },
    },
    { name: 'idempotencyKey', type: 'text', required: true, unique: true, index: true },
    { name: 'jobId', type: 'text' },
    { name: 'expiresAt', type: 'date' },
    { name: 'note', type: 'text' },
  ],
}
