import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * Personal API keys for the MCP server / API (connect Claude or other MCP clients).
 * Format shown once: vk_<prefix>_<secret>. Only SHA-256(secret) is stored. Users manage keys through
 * /api/keys (never this collection directly).
 */
export const ApiKeys: CollectionConfig = {
  slug: 'api-keys',
  admin: { defaultColumns: ['name', 'user', 'prefix', 'lastUsedAt', 'revokedAt'], group: 'People' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'name', type: 'text', required: true, maxLength: 60 },
    { name: 'prefix', type: 'text', required: true, unique: true, index: true },
    { name: 'secretHash', type: 'text', required: true },
    { name: 'scopes', type: 'select', hasMany: true, options: ['projects:read', 'projects:write', 'render', 'minutes:use'], defaultValue: ['projects:read', 'projects:write', 'render', 'minutes:use'] },
    { name: 'lastUsedAt', type: 'date' },
    { name: 'revokedAt', type: 'date' },
  ],
}
