import type { CollectionConfig } from 'payload'
import { isAdmin, selfOrAdmin } from '../lib/access'

/** Every verified provider webhook, stored once (unique eventKey). */
export const Payments: CollectionConfig = {
  slug: 'payments',
  admin: { defaultColumns: ['provider', 'event', 'status', 'amountMinor', 'user'] },
  access: { read: selfOrAdmin('user'), create: isAdmin, update: isAdmin, delete: () => false },
  fields: [
    { name: 'provider', type: 'select', options: ['razorpay', 'stripe'], required: true },
    { name: 'eventKey', type: 'text', required: true, unique: true, index: true },
    { name: 'event', type: 'text', required: true },
    { name: 'status', type: 'select', options: ['captured', 'failed', 'refunded', 'ignored'], required: true },
    { name: 'amountMinor', type: 'number' },
    { name: 'currency', type: 'text' },
    { name: 'user', type: 'relationship', relationTo: 'users' },
    { name: 'plan', type: 'relationship', relationTo: 'plans' },
    { name: 'testMode', type: 'checkbox', defaultValue: true },
    { name: 'raw', type: 'json' },
  ],
}
