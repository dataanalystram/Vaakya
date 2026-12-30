import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * Single-use, short-lived auth tokens: email verification links, password-reset links and the
 * "second step" ticket of a TOTP sign-in. Only a SHA-256 of the token is stored. Admin-only.
 */
export const AuthTokens: CollectionConfig = {
  slug: 'auth-tokens',
  admin: { defaultColumns: ['purpose', 'user', 'expiresAt', 'usedAt'], group: 'People', hidden: ({ user }) => user?.role !== 'admin' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'purpose', type: 'select', required: true, options: ['verify-email', 'reset-password', 'mfa-ticket'], index: true },
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'tokenHash', type: 'text', required: true, unique: true, index: true },
    { name: 'expiresAt', type: 'date', required: true },
    { name: 'usedAt', type: 'date' },
    { name: 'meta', type: 'json' },
  ],
}
