import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/** One-time email sign-in codes (hashed; 10-minute expiry; 5 attempts). Admin-only. */
export const LoginCodes: CollectionConfig = {
  slug: 'login-codes',
  admin: { defaultColumns: ['email', 'expiresAt', 'attempts', 'usedAt'], group: 'People' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'email', type: 'email', required: true, index: true },
    { name: 'codeHash', type: 'text', required: true },
    { name: 'expiresAt', type: 'date', required: true },
    { name: 'attempts', type: 'number', defaultValue: 0 },
    { name: 'usedAt', type: 'date' },
    { name: 'deviceHash', type: 'text' },
  ],
}
