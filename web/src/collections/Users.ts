import type { CollectionConfig, FieldAccess } from 'payload'
import { isAdmin, isAdminField, selfOrAdmin } from '../lib/access'
import { sessionStrategy } from '../lib/auth/session'
import { apiKeyStrategy } from '../lib/auth/apikey'

const never: FieldAccess = () => false

/**
 * Accounts. Payload's built-in password strategy is disabled: Vaakya runs its own auth
 * (lib/auth/*): argon2id passwords, email codes, Google OIDC, optional TOTP, rotating DB-backed
 * sessions in an httpOnly cookie. Admins sign in the same way and then open /admin.
 * Secret fields are never readable through the API (field access `never`); server code reads them
 * with overrideAccess.
 */
export const Users: CollectionConfig = {
  slug: 'users',
  admin: { useAsTitle: 'email', defaultColumns: ['email', 'role', 'plan', 'createdAt'], group: 'People' },
  auth: {
    disableLocalStrategy: { enableFields: true, optionalPassword: true },
    strategies: [sessionStrategy, apiKeyStrategy],
    useSessions: false,
  },
  access: {
    read: selfOrAdmin('id'),
    update: selfOrAdmin('id'),
    delete: isAdmin,
    create: isAdmin, // customers are created by /api/auth/* (server side)
    admin: ({ req }) => req.user?.role === 'admin',
  },
  fields: [
    { name: 'name', type: 'text', maxLength: 80 },
    {
      name: 'role',
      type: 'select',
      options: ['user', 'admin'],
      defaultValue: 'user',
      required: true,
      access: { update: isAdminField, create: isAdminField },
    },
    {
      name: 'plan',
      type: 'relationship',
      relationTo: 'plans',
      admin: { description: 'Current plan (set by payments / admin)' },
      access: { update: isAdminField, create: isAdminField },
    },
    { name: 'planExpiresAt', type: 'date', access: { update: isAdminField, create: isAdminField } },
    { name: 'emailVerifiedAt', type: 'date', access: { update: isAdminField, create: isAdminField } },
    {
      name: 'signupSource',
      type: 'select',
      options: ['password', 'email-otp', 'google', 'apple', 'admin'],
      access: { update: isAdminField, create: isAdminField },
    },
    // ---- credentials (never readable through the API) ----
    { name: 'passwordHash', type: 'text', hidden: true, access: { read: never, update: never, create: never } },
    { name: 'passwordUpdatedAt', type: 'date', admin: { readOnly: true }, access: { update: never, create: never } },
    { name: 'googleSub', type: 'text', index: true, admin: { readOnly: true }, access: { update: never, create: never } },
    { name: 'failedLogins', type: 'number', defaultValue: 0, admin: { readOnly: true }, access: { update: isAdminField, create: never } },
    { name: 'lockedUntil', type: 'date', admin: { readOnly: true }, access: { update: isAdminField, create: never } },
    { name: 'lockouts', type: 'number', defaultValue: 0, admin: { readOnly: true }, access: { update: isAdminField, create: never } },
    { name: 'totpSecretEnc', type: 'text', hidden: true, access: { read: never, update: never, create: never } },
    { name: 'totpPendingEnc', type: 'text', hidden: true, access: { read: never, update: never, create: never } },
    { name: 'totpEnabled', type: 'checkbox', defaultValue: false, admin: { readOnly: true }, access: { update: never, create: never } },
    { name: 'recoveryCodes', type: 'json', hidden: true, access: { read: never, update: never, create: never } },
    // ---- trial / abuse ----
    {
      name: 'trialBlocked',
      type: 'checkbox',
      defaultValue: false,
      admin: { description: 'Free monthly minutes withheld (abuse guard: too many free accounts from one device).' },
      access: { update: isAdminField, create: isAdminField },
    },
    { name: 'trialBlockedReason', type: 'text', access: { update: isAdminField, create: isAdminField } },
    {
      name: 'accountStatus',
      type: 'select',
      options: ['active', 'minor-pending-consent', 'blocked-under-13', 'deleted'],
      defaultValue: 'active',
      access: { update: isAdminField, create: isAdminField },
    },
    { name: 'onboardedAt', type: 'date' },
    { name: 'tourDoneAt', type: 'date' },
    { name: 'preferences', type: 'json', admin: { description: 'UI defaults (language, script, favourite styles/fonts).' } },
    {
      name: 'routingProfile',
      type: 'json',
      access: { update: isAdminField, create: isAdminField }, // users change it through /api/me/routing (validated)
      admin: { description: 'Language & AI: per language × task (transcribe / Roman / translate) built-in or own provider. Engine RoutingProfile JSON {version, rules[]}; edited via /api/me/routing.' },
    },
  ],
}
