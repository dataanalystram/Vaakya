import type { CollectionConfig } from 'payload'
import { isAdmin, selfOrAdmin } from '../lib/access'

export const Subscriptions: CollectionConfig = {
  slug: 'subscriptions',
  admin: { defaultColumns: ['user', 'plan', 'status', 'periodEnd'] },
  access: { read: selfOrAdmin('user'), create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'plan', type: 'relationship', relationTo: 'plans', required: true },
    { name: 'status', type: 'select', options: ['active', 'expired', 'cancelled'], defaultValue: 'active' },
    { name: 'billing', type: 'select', options: ['once', 'monthly', 'yearly'], defaultValue: 'monthly' },
    { name: 'periodStart', type: 'date', required: true },
    { name: 'periodEnd', type: 'date' },
    { name: 'provider', type: 'select', options: ['razorpay', 'stripe', 'manual'], required: true },
    { name: 'providerRef', type: 'text', index: true },
  ],
}
