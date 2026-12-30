/**
 * Auth service: the account logic behind /api/auth/* (kept free of HTTP details so integration tests
 * can drive it directly). Every function returns plain data; endpoints.ts turns it into responses.
 */
import type { Payload } from 'payload'
import { ensureFreeMinutes } from '../minutes'
import { base32Encode, decrypt, encrypt, keyedHash, numericCode, randomToken, safeEqual, sha256, verifyTotp } from './crypto'
import { sendMail, templates } from './email'
import { checkPolicy, hashPassword, isBreached, needsRehash, verifyPassword } from './password'
import { createSession, revokeSessions } from './session'
import crypto from 'node:crypto'

export const LOCK_AFTER = 5
export const LOCK_BASE_MS = 15 * 60_000
export const OTP_TTL_MS = 10 * 60_000
export const OTP_MAX_ATTEMPTS = 5
export const OTP_RESEND_MS = 30_000
export const VERIFY_TTL_MS = 24 * 3600_000
export const RESET_TTL_MS = 30 * 60_000
export const MFA_TTL_MS = 5 * 60_000
export const FREE_ACCOUNTS_PER_DEVICE = 2

export const normEmail = (e: unknown) => String(e ?? '').trim().toLowerCase()
export const validEmail = (e: string) => /^[^\s@]{1,64}@[^\s@]{1,190}\.[a-z]{2,24}$/i.test(e) && e.length <= 254

const DISPOSABLE = new Set(['mailinator.com', 'guerrillamail.com', '10minutemail.com', 'tempmail.com', 'temp-mail.org', 'yopmail.com', 'trashmail.com', 'sharklasers.com', 'getnada.com', 'dispostable.com', 'maildrop.cc', 'throwawaymail.com'])
export const isDisposable = (email: string) => DISPOSABLE.has(email.split('@')[1] ?? '')

export class AuthError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
    public extra: Record<string, unknown> = {},
  ) {
    super(message)
  }
}

export type SignedIn = { kind: 'session'; userId: string | number; cookie: string; signedOut: number; isNew: boolean }
export type NeedsMfa = { kind: 'mfa'; ticket: string }

async function findUserByEmail(payload: Payload, email: string) {
  const r = await payload.find({ collection: 'users', where: { email: { equals: email } }, limit: 1, depth: 0, overrideAccess: true, showHiddenFields: true })
  return r.docs[0] as (Record<string, any> & { id: string | number }) | undefined
}

async function issueToken(payload: Payload, userId: string | number, purpose: 'verify-email' | 'reset-password' | 'mfa-ticket', ttl: number, meta?: unknown) {
  const token = randomToken(32)
  await payload.create({
    collection: 'auth-tokens',
    overrideAccess: true,
    data: { purpose, user: userId as never, tokenHash: sha256(token), expiresAt: new Date(Date.now() + ttl).toISOString(), meta: meta as never },
  })
  return token
}

/** Consume a single-use token; returns its doc or throws. */
async function consumeToken(payload: Payload, token: string, purpose: string) {
  if (!token || token.length > 100) throw new AuthError(400, 'bad-token', 'This link is invalid.')
  const r = await payload.find({ collection: 'auth-tokens', where: { tokenHash: { equals: sha256(token) } }, limit: 1, depth: 0, overrideAccess: true })
  const t = r.docs[0]
  if (!t || t.purpose !== purpose) throw new AuthError(400, 'bad-token', 'This link is invalid.')
  if (t.usedAt) throw new AuthError(400, 'used-token', 'This link was already used.')
  if (new Date(t.expiresAt as string).getTime() < Date.now()) throw new AuthError(400, 'expired-token', 'This link has expired. Ask for a new one.')
  await payload.update({ collection: 'auth-tokens', id: t.id, overrideAccess: true, data: { usedAt: new Date().toISOString() } })
  return t
}

/** Trial abuse guard: free minutes only for the first N verified accounts seen on one device. */
async function trialAllowed(payload: Payload, userId: string | number, deviceId?: string | null) {
  if (!deviceId) return true
  const h = keyedHash('device', deviceId)
  const r = await payload.find({ collection: 'sessions', where: { deviceHash: { equals: h } }, limit: 200, depth: 0, overrideAccess: true })
  const others = new Set(r.docs.map((s) => String(typeof s.user === 'object' ? (s.user as { id: unknown }).id : s.user)).filter((u) => u !== String(userId)))
  return others.size < FREE_ACCOUNTS_PER_DEVICE
}

async function markVerified(payload: Payload, user: { id: string | number; emailVerifiedAt?: unknown; trialBlocked?: boolean | null }, deviceId?: string | null) {
  if (!user.emailVerifiedAt) {
    const ok = await trialAllowed(payload, user.id, deviceId)
    await payload.update({
      collection: 'users',
      id: user.id,
      overrideAccess: true,
      data: { emailVerifiedAt: new Date().toISOString(), ...(ok ? {} : { trialBlocked: true, trialBlockedReason: 'several free accounts on one device' }) },
    })
    user = { ...user, trialBlocked: user.trialBlocked || !ok }
  }
  await ensureFreeMinutes(payload, user)
}

async function startSession(payload: Payload, user: Record<string, any>, headers: Headers, via: 'password' | 'email-code' | 'google' | 'reset' | 'signup', deviceId?: string | null, isNew = false): Promise<SignedIn | NeedsMfa> {
  if (user.accountStatus === 'deleted' || user.accountStatus === 'blocked-under-13') throw new AuthError(403, 'account-closed', 'This account is closed.')
  if (user.totpEnabled) {
    const ticket = await issueToken(payload, user.id, 'mfa-ticket', MFA_TTL_MS, { via, deviceId: deviceId ?? null })
    return { kind: 'mfa', ticket }
  }
  const s = await createSession(payload, user.id, headers, via, deviceId)
  return { kind: 'session', userId: user.id, cookie: s.cookie, signedOut: s.signedOut, isNew }
}

// ---------------------------------------------------------------- password accounts
export async function signUp(payload: Payload, input: { email: unknown; password: unknown; name?: unknown; deviceId?: string | null }, headers: Headers) {
  const email = normEmail(input.email)
  const password = String(input.password ?? '')
  if (!validEmail(email)) throw new AuthError(400, 'bad-email', 'Enter a valid email address.')
  if (isDisposable(email)) throw new AuthError(400, 'disposable-email', 'Please use a permanent email address.')
  const pol = checkPolicy(password, email)
  if (!pol.ok) throw new AuthError(400, 'weak-password', pol.reason)
  if (await isBreached(password)) throw new AuthError(400, 'breached-password', 'This password appeared in a data breach. Pick another one.')
  const existing = await findUserByEmail(payload, email)
  if (existing) {
    // Do not reveal whether the email is registered: same answer, and tell the real owner.
    await sendMail({ to: email, subject: 'Someone tried to create an account with your email', text: 'You already have an account. Sign in, or reset your password if you forgot it. If this was not you, you can ignore this email.', tag: 'signup-existing' })
    await hashPassword(password) // equal timing
    return { result: null, checkEmail: true }
  }
  const user = await payload.create({
    collection: 'users',
    overrideAccess: true,
    data: { email, name: typeof input.name === 'string' ? input.name.slice(0, 80) : undefined, role: 'user', signupSource: 'password' } as never,
  })
  await payload.update({ collection: 'users', id: user.id, overrideAccess: true, data: { passwordHash: await hashPassword(password), passwordUpdatedAt: new Date().toISOString() } as never })
  const token = await issueToken(payload, user.id, 'verify-email', VERIFY_TTL_MS)
  await sendMail({ to: email, ...templates.verify(token) })
  const result = await startSession(payload, user as never, headers, 'signup', input.deviceId, true)
  return { result, checkEmail: true }
}

export async function signIn(payload: Payload, input: { email: unknown; password: unknown; deviceId?: string | null }, headers: Headers) {
  const email = normEmail(input.email)
  const password = String(input.password ?? '')
  const user = await findUserByEmail(payload, email)
  const generic = new AuthError(401, 'bad-credentials', 'Email or password is wrong.')
  if (!user) {
    await verifyPassword(password, null)
    throw generic
  }
  const now = Date.now()
  if (user.lockedUntil && new Date(user.lockedUntil).getTime() > now) {
    const mins = Math.ceil((new Date(user.lockedUntil).getTime() - now) / 60_000)
    throw new AuthError(423, 'locked', `Too many wrong passwords. Try again in ${mins} min, or sign in with an email code.`, { retryAfter: mins * 60 })
  }
  const ok = await verifyPassword(password, user.passwordHash)
  if (!ok) {
    const fails = Number(user.failedLogins ?? 0) + 1
    if (fails >= LOCK_AFTER) {
      const lockouts = Number(user.lockouts ?? 0)
      const ms = Math.min(LOCK_BASE_MS * 2 ** lockouts, 24 * 3600_000)
      await payload.update({ collection: 'users', id: user.id, overrideAccess: true, data: { failedLogins: 0, lockouts: lockouts + 1, lockedUntil: new Date(now + ms).toISOString() } })
      await sendMail({ to: email, ...templates.lockout() })
      throw new AuthError(423, 'locked', `Too many wrong passwords. Try again in ${Math.ceil(ms / 60_000)} min, or sign in with an email code.`, { retryAfter: ms / 1000 })
    }
    await payload.update({ collection: 'users', id: user.id, overrideAccess: true, data: { failedLogins: fails } })
    throw generic
  }
  const data: Record<string, unknown> = { failedLogins: 0, lockedUntil: null, lockouts: 0 }
  if (needsRehash(user.passwordHash)) data.passwordHash = await hashPassword(password)
  await payload.update({ collection: 'users', id: user.id, overrideAccess: true, data: data as never })
  return startSession(payload, user, headers, 'password', input.deviceId)
}

export async function verifyEmail(payload: Payload, token: string, deviceId?: string | null) {
  const t = await consumeToken(payload, token, 'verify-email')
  const userId = typeof t.user === 'object' ? (t.user as { id: string | number }).id : (t.user as string | number)
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  await markVerified(payload, user as never, deviceId)
  return { userId }
}

export async function resendVerification(payload: Payload, userId: string | number) {
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  if (user.emailVerifiedAt) return { already: true }
  const token = await issueToken(payload, user.id, 'verify-email', VERIFY_TTL_MS)
  await sendMail({ to: user.email as string, ...templates.verify(token) })
  return { sent: true }
}

export async function forgotPassword(payload: Payload, emailIn: unknown) {
  const email = normEmail(emailIn)
  const user = validEmail(email) ? await findUserByEmail(payload, email) : undefined
  if (user && user.accountStatus !== 'deleted') {
    const token = await issueToken(payload, user.id, 'reset-password', RESET_TTL_MS)
    await sendMail({ to: email, ...templates.reset(token) })
  }
  return { sent: true } // same answer either way
}

export async function resetPassword(payload: Payload, token: string, password: string, headers: Headers, deviceId?: string | null) {
  // check the new password before spending the single-use link
  const pre = checkPolicy(password)
  if (!pre.ok) throw new AuthError(400, 'weak-password', pre.reason)
  const t = await consumeToken(payload, token, 'reset-password')
  const userId = typeof t.user === 'object' ? (t.user as { id: string | number }).id : (t.user as string | number)
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true, showHiddenFields: true })
  const pol = checkPolicy(password, user.email as string)
  if (!pol.ok) throw new AuthError(400, 'weak-password', pol.reason)
  if (await isBreached(password)) throw new AuthError(400, 'breached-password', 'This password appeared in a data breach. Pick another one.')
  await payload.update({
    collection: 'users',
    id: userId,
    overrideAccess: true,
    data: { passwordHash: await hashPassword(password), passwordUpdatedAt: new Date().toISOString(), failedLogins: 0, lockedUntil: null, lockouts: 0 } as never,
  })
  await revokeSessions(payload, userId, 'password-changed')
  // the reset link proves control of the mailbox
  await markVerified(payload, user as never, deviceId)
  await sendMail({ to: user.email as string, ...templates.passwordChanged() })
  return startSession(payload, { ...user, totpEnabled: user.totpEnabled }, headers, 'reset', deviceId)
}

export async function changePassword(payload: Payload, userId: string | number, current: string, next: string, keepSessionId: string | number) {
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true, showHiddenFields: true })
  if (user.passwordHash && !(await verifyPassword(current, user.passwordHash as string))) throw new AuthError(401, 'bad-credentials', 'Current password is wrong.')
  const pol = checkPolicy(next, user.email as string)
  if (!pol.ok) throw new AuthError(400, 'weak-password', pol.reason)
  if (await isBreached(next)) throw new AuthError(400, 'breached-password', 'This password appeared in a data breach. Pick another one.')
  await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { passwordHash: await hashPassword(next), passwordUpdatedAt: new Date().toISOString() } as never })
  const n = await revokeSessions(payload, userId, 'password-changed', keepSessionId)
  await sendMail({ to: user.email as string, ...templates.passwordChanged() })
  return { signedOut: n }
}

// ---------------------------------------------------------------- email one-time codes
export async function requestCode(payload: Payload, emailIn: unknown, deviceId?: string | null) {
  const email = normEmail(emailIn)
  if (!validEmail(email)) throw new AuthError(400, 'bad-email', 'Enter a valid email address.')
  if (isDisposable(email)) throw new AuthError(400, 'disposable-email', 'Please use a permanent email address.')
  const recent = await payload.find({ collection: 'login-codes', where: { email: { equals: email } }, sort: '-createdAt', limit: 1, depth: 0, overrideAccess: true })
  const last = recent.docs[0]
  if (last && Date.now() - new Date(last.createdAt as string).getTime() < OTP_RESEND_MS)
    throw new AuthError(429, 'too-soon', 'A code was just sent. Wait a few seconds before asking again.', { retryAfter: 30 })
  const code = numericCode(6)
  await payload.create({
    collection: 'login-codes',
    overrideAccess: true,
    data: { email, codeHash: keyedHash('otp', `${email}:${code}`), expiresAt: new Date(Date.now() + OTP_TTL_MS).toISOString(), attempts: 0, deviceHash: deviceId ? keyedHash('device', deviceId) : undefined },
  })
  await sendMail({ to: email, ...templates.code(code) })
  return { sent: true }
}

export async function verifyCode(payload: Payload, emailIn: unknown, codeIn: unknown, headers: Headers, deviceId?: string | null) {
  const email = normEmail(emailIn)
  const code = String(codeIn ?? '').replace(/\D/g, '')
  const r = await payload.find({ collection: 'login-codes', where: { and: [{ email: { equals: email } }, { usedAt: { exists: false } }] }, sort: '-createdAt', limit: 1, depth: 0, overrideAccess: true })
  const c = r.docs[0]
  const bad = new AuthError(401, 'bad-code', 'That code is wrong or has expired.')
  if (!c || new Date(c.expiresAt as string).getTime() < Date.now()) throw bad
  if (Number(c.attempts ?? 0) >= OTP_MAX_ATTEMPTS) throw new AuthError(429, 'too-many-attempts', 'Too many wrong codes. Ask for a new one.')
  if (!safeEqual(keyedHash('otp', `${email}:${code}`), String(c.codeHash))) {
    await payload.update({ collection: 'login-codes', id: c.id, overrideAccess: true, data: { attempts: Number(c.attempts ?? 0) + 1 } })
    throw bad
  }
  await payload.update({ collection: 'login-codes', id: c.id, overrideAccess: true, data: { usedAt: new Date().toISOString() } })
  let user = await findUserByEmail(payload, email)
  let isNew = false
  if (!user) {
    user = (await payload.create({ collection: 'users', overrideAccess: true, data: { email, role: 'user', signupSource: 'email-otp' } as never })) as never
    isNew = true
  }
  await markVerified(payload, user as never, deviceId)
  return startSession(payload, { ...user!, emailVerifiedAt: true }, headers, 'email-code', deviceId, isNew)
}

// ---------------------------------------------------------------- Google (after OIDC verification)
export async function googleSignIn(payload: Payload, id: { sub: string; email: string; name?: string }, headers: Headers, deviceId?: string | null) {
  const bySub = await payload.find({ collection: 'users', where: { googleSub: { equals: id.sub } }, limit: 1, depth: 0, overrideAccess: true, showHiddenFields: true })
  let user = bySub.docs[0] as Record<string, any> | undefined
  let isNew = false
  if (!user) {
    user = await findUserByEmail(payload, id.email)
    if (user) {
      if (user.googleSub && user.googleSub !== id.sub) throw new AuthError(409, 'google-mismatch', 'This email is linked to a different Google account.')
      // Account linking. If the existing account never proved its email, someone else may have
      // pre-registered it: drop its password and sessions before linking (pre-hijack defence).
      const data: Record<string, unknown> = { googleSub: id.sub }
      if (!user.emailVerifiedAt) {
        data.passwordHash = null
        await revokeSessions(payload, user.id, 'admin')
      }
      await payload.update({ collection: 'users', id: user.id, overrideAccess: true, data: data as never })
    } else {
      user = (await payload.create({ collection: 'users', overrideAccess: true, data: { email: id.email, name: id.name?.slice(0, 80), role: 'user', signupSource: 'google' } as never })) as unknown as Record<string, any>
      await payload.update({ collection: 'users', id: user!.id, overrideAccess: true, data: { googleSub: id.sub } as never })
      isNew = true
    }
  }
  await markVerified(payload, user as never, deviceId)
  return startSession(payload, user!, headers, 'google', deviceId, isNew)
}

// ---------------------------------------------------------------- TOTP second factor
export async function totpSetup(payload: Payload, userId: string | number) {
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  const secret = base32Encode(crypto.randomBytes(20))
  await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { totpPendingEnc: encrypt(secret) } as never })
  const label = encodeURIComponent(`Vaakya:${user.email}`)
  return { secret, otpauth: `otpauth://totp/${label}?secret=${secret}&issuer=Vaakya&algorithm=SHA1&digits=6&period=30` }
}

export async function totpEnable(payload: Payload, userId: string | number, code: string) {
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true, showHiddenFields: true })
  if (!user.totpPendingEnc) throw new AuthError(400, 'no-setup', 'Start two-step setup first.')
  const secret = decrypt(user.totpPendingEnc as string)
  if (verifyTotp(secret, code) === null) throw new AuthError(400, 'bad-code', 'That code is wrong. Check the time on your phone and try again.')
  const recovery = Array.from({ length: 8 }, () => randomToken(6).replace(/[-_]/g, 'x').slice(0, 8).toUpperCase())
  await payload.update({
    collection: 'users',
    id: userId,
    overrideAccess: true,
    data: { totpSecretEnc: encrypt(secret), totpPendingEnc: null, totpEnabled: true, recoveryCodes: recovery.map((c) => keyedHash('recovery', c)) } as never,
  })
  return { enabled: true, recoveryCodes: recovery }
}

export async function totpDisable(payload: Payload, userId: string | number, code: string) {
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true, showHiddenFields: true })
  if (!user.totpEnabled) return { enabled: false }
  if (!checkSecondFactor(user as never, code).ok) throw new AuthError(400, 'bad-code', 'That code is wrong.')
  await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { totpSecretEnc: null, totpEnabled: false, recoveryCodes: null } as never })
  return { enabled: false }
}

function checkSecondFactor(user: { totpSecretEnc?: string; recoveryCodes?: string[] | null }, codeIn: string): { ok: boolean; usedRecovery?: string } {
  const code = codeIn.trim().toUpperCase()
  if (/^\d{6}$/.test(code) && user.totpSecretEnc && verifyTotp(decrypt(user.totpSecretEnc), code) !== null) return { ok: true }
  const h = keyedHash('recovery', code)
  if ((user.recoveryCodes ?? []).includes(h)) return { ok: true, usedRecovery: h }
  return { ok: false }
}

export async function mfaVerify(payload: Payload, ticket: string, code: string, headers: Headers) {
  const t = await consumeToken(payload, ticket, 'mfa-ticket').catch(() => {
    throw new AuthError(401, 'bad-ticket', 'Sign-in expired. Start again.')
  })
  const userId = typeof t.user === 'object' ? (t.user as { id: string | number }).id : (t.user as string | number)
  const user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true, showHiddenFields: true })
  const r = checkSecondFactor(user as never, code)
  if (!r.ok) {
    // let the user retry with the same ticket for its remaining lifetime
    await payload.update({ collection: 'auth-tokens', id: t.id, overrideAccess: true, data: { usedAt: null } })
    throw new AuthError(401, 'bad-code', 'That code is wrong.')
  }
  if (r.usedRecovery)
    await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { recoveryCodes: ((user.recoveryCodes as string[]) ?? []).filter((x) => x !== r.usedRecovery) } as never })
  const meta = (t.meta ?? {}) as { via?: 'password'; deviceId?: string | null }
  const s = await createSession(payload, userId, headers, meta.via ?? 'password', meta.deviceId)
  return { kind: 'session', userId, cookie: s.cookie, signedOut: s.signedOut, isNew: false } as SignedIn
}
