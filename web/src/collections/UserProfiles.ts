import type { CollectionConfig } from 'payload'
import { isAdmin, selfOrAdmin } from '../lib/access'

/**
 * "Get to know you" survey (R11). Every field optional. Purpose-limited (personalised defaults +
 * aggregate analytics with k ≥ 10), never sold or shared. Users can export or delete it any time
 * (DPDP Act 2023 / GDPR). Minors (13–17): optional fields are only stored after a parent/guardian
 * confirmation; under-13 cannot hold an account.
 */
export const AGE_BANDS = ['under-13', '13-17', '18-24', '25-34', '35-44', '45-plus', 'prefer-not'] as const
export const GENDERS = ['woman', 'man', 'non-binary', 'self-describe', 'prefer-not'] as const
export const ROLES = ['creator', 'editor', 'agency', 'educator', 'business', 'student', 'other'] as const
export const MAKES = ['reels-shorts', 'youtube-long', 'podcasts', 'courses', 'ads', 'vlogs', 'music', 'other'] as const
export const HEARD_FROM = ['instagram', 'youtube', 'friend', 'search', 'whatsapp', 'x-twitter', 'linkedin', 'other'] as const
export const FOLLOWERS = ['under-1k', '1k-10k', '10k-100k', '100k-1m', '1m-plus', 'prefer-not'] as const
export const CONSENT_VERSION = '2026-12-23'

export const UserProfiles: CollectionConfig = {
  slug: 'user-profiles',
  admin: { defaultColumns: ['user', 'ageBand', 'role', 'updatedAt'], group: 'People' },
  access: { read: selfOrAdmin('user'), create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, unique: true, index: true },
    { name: 'ageBand', type: 'select', options: [...AGE_BANDS] },
    { name: 'gender', type: 'select', options: [...GENDERS] },
    { name: 'genderSelfDescribe', type: 'text', maxLength: 40 },
    { name: 'role', type: 'select', options: [...ROLES] },
    { name: 'makes', type: 'select', hasMany: true, options: [...MAKES] },
    { name: 'languages', type: 'json', admin: { description: 'ISO codes the user creates in' } },
    { name: 'heardFrom', type: 'select', options: [...HEARD_FROM] },
    { name: 'followerRange', type: 'select', options: [...FOLLOWERS] },
    { name: 'consentVersion', type: 'text' },
    { name: 'consentedAt', type: 'date' },
    {
      name: 'purposes',
      type: 'select',
      hasMany: true,
      options: ['personalisation', 'aggregate-analytics'],
      admin: { description: 'What the user agreed the answers may be used for.' },
    },
    { name: 'guardianConsentAt', type: 'date', admin: { description: '13–17 only: parent/guardian confirmation (DPDP s.9).' } },
    { name: 'completedSteps', type: 'number', defaultValue: 0 },
    { name: 'skipped', type: 'checkbox', defaultValue: false },
  ],
}
