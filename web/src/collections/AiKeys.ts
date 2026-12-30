import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * "Use your own AI" keys (BYOK). Envelope-encrypted (lib/byok/vault.ts); the full key is never
 * returned by any API. Used only for the owner's jobs. Users manage them via /api/byok.
 */
export const AiKeys: CollectionConfig = {
  slug: 'ai-keys',
  admin: { defaultColumns: ['user', 'provider', 'status', 'lastTestedAt'], group: 'People' },
  access: { read: isAdmin, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'provider', type: 'text', required: true, index: true },
    { name: 'sealed', type: 'text', hidden: true, access: { read: () => false } },
    { name: 'masked', type: 'text' },
    { name: 'baseUrl', type: 'text' },
    { name: 'model', type: 'text' },
    { name: 'useFor', type: 'select', hasMany: true, options: ['asr', 'llm', 'tts'] },
    { name: 'status', type: 'select', options: ['untested', 'ok', 'failed', 'format-ok'], defaultValue: 'untested' },
    { name: 'lastTestedAt', type: 'date' },
    { name: 'lastError', type: 'text' },
  ],
}
