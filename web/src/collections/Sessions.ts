import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * Signed-in devices. Fair multi-device: each plan allows N concurrent sessions (soft limit). Signing
 * in on one more device quietly signs out the least-recently-used one — no blocking modal, no monthly
 * removal quota. Session tokens are stored only as SHA-256 hashes; users see their devices through
 * /api/auth/sessions (never this collection directly).
 */
export const Sessions: CollectionConfig = {
  slug: 'sessions',
  admin: { defaultColumns: ['user', 'label', 'lastSeenAt', 'revokedAt'], group: 'People' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'keyHash', type: 'text', required: true, unique: true, index: true, admin: { readOnly: true } },
    { name: 'deviceHash', type: 'text', index: true, admin: { readOnly: true } },
    { name: 'label', type: 'text' },
    { name: 'platform', type: 'select', options: ['web', 'ios', 'android', 'desktop'], defaultValue: 'web' },
    { name: 'userAgent', type: 'text', admin: { description: 'Coarse browser/OS label only' } },
    { name: 'ipHint', type: 'text', admin: { description: 'Truncated IP (/24 or /48) for the device list' } },
    { name: 'createdVia', type: 'select', options: ['password', 'email-code', 'google', 'reset', 'signup'] },
    { name: 'rotatedAt', type: 'date' },
    { name: 'prevKeyHash', type: 'text', index: true, admin: { readOnly: true, description: 'Previous token, valid for a short grace after rotation' } },
    { name: 'expiresAt', type: 'date', required: true },
    { name: 'lastSeenAt', type: 'date' },
    { name: 'revokedAt', type: 'date' },
    { name: 'revokedReason', type: 'select', options: ['user', 'other-devices', 'device-limit', 'admin', 'account-deleted', 'password-changed', 'expired'] },
  ],
}
