/**
 * DB-backed sessions in an httpOnly cookie.
 *  - Token: 256-bit random, only its SHA-256 is stored (`sessions.keyHash`).
 *  - Cookie: `__Host-vaakya_sid` (Secure, Path=/, no Domain) on https; `vaakya_sid` on plain-http dev.
 *    HttpOnly, SameSite=Lax (needed for the OAuth redirect back), Max-Age 30 days.
 *  - Rotation: a new token every 24 h of use (old one accepted for 2 minutes to absorb parallel
 *    requests), idle expiry 14 days, absolute expiry 30 days from the last rotation.
 *  - Soft device limit: plan.devices active sessions; signing in on one more device signs out the
 *    least-recently-used one (no blocking modal, R9). Users can sign out any device or all others.
 */
import type { AuthStrategy, Payload } from 'payload'
import { keyedHash, randomToken, sha256 } from './crypto'

export const SESSION_TTL_MS = 30 * 86400_000
export const IDLE_MS = 14 * 86400_000
export const ROTATE_MS = 24 * 3600_000
export const ROTATE_GRACE_MS = 2 * 60_000
const TOUCH_MS = 5 * 60_000
export const DEFAULT_DEVICE_LIMIT = 2

export const isSecure = () =>
  process.env.COOKIE_SECURE === '1' || (process.env.COOKIE_SECURE !== '0' && (process.env.APP_URL || '').startsWith('https://'))
export const cookieName = () => (isSecure() ? '__Host-vaakya_sid' : 'vaakya_sid')

export function sessionCookie(token: string, maxAgeSec = SESSION_TTL_MS / 1000) {
  return [`${cookieName()}=${token}`, 'Path=/', 'HttpOnly', 'SameSite=Lax', `Max-Age=${maxAgeSec}`, ...(isSecure() ? ['Secure'] : [])].join('; ')
}
export const clearCookie = () => sessionCookie('', 0)

export function readCookie(headers: Headers, name: string): string | null {
  const raw = headers.get('cookie')
  if (!raw) return null
  for (const part of raw.split(';')) {
    const i = part.indexOf('=')
    if (i > 0 && part.slice(0, i).trim() === name) return decodeURIComponent(part.slice(i + 1).trim())
  }
  return null
}

export function clientIp(headers: Headers) {
  return (
    headers.get('cf-connecting-ip') ||
    headers.get('x-forwarded-for')?.split(',')[0]?.trim() ||
    headers.get('x-real-ip') ||
    '0.0.0.0'
  )
}

/** Truncated IP for the device list (/24 for IPv4, /48 for IPv6). */
export function ipHint(ip: string) {
  if (ip.includes(':')) return ip.split(':').slice(0, 3).join(':') + '::/48'
  const p = ip.split('.')
  return p.length === 4 ? `${p[0]}.${p[1]}.${p[2]}.0/24` : 'unknown'
}

/** "Chrome on Android" style label; no full UA string is stored. */
export function deviceLabel(ua: string | null) {
  const u = ua || ''
  const browser = /Edg\//.test(u) ? 'Edge' : /Firefox\//.test(u) ? 'Firefox' : /Chrome\//.test(u) ? 'Chrome' : /Safari\//.test(u) ? 'Safari' : /Vaakya/i.test(u) ? 'Vaakya app' : 'Browser'
  const os = /Android/.test(u) ? 'Android' : /iPhone|iPad/.test(u) ? 'iOS' : /Mac OS X/.test(u) ? 'macOS' : /Windows/.test(u) ? 'Windows' : /Linux/.test(u) ? 'Linux' : 'unknown OS'
  const platform = /Android/.test(u) ? 'android' : /iPhone|iPad/.test(u) ? 'ios' : /Vaakya/i.test(u) ? 'desktop' : 'web'
  return { label: `${browser} on ${os}`, platform: platform as 'web' | 'ios' | 'android' | 'desktop' }
}

type Via = 'password' | 'email-code' | 'google' | 'reset' | 'signup'

async function deviceLimit(payload: Payload, userId: string | number) {
  const u = await payload.findByID({ collection: 'users', id: userId, depth: 1, overrideAccess: true })
  const plan = u.plan as { devices?: number | null } | null
  const active = u.planExpiresAt ? new Date(u.planExpiresAt as string).getTime() > Date.now() : true
  return Math.max(1, (active && plan?.devices) || DEFAULT_DEVICE_LIMIT)
}

export async function activeSessions(payload: Payload, userId: string | number) {
  const r = await payload.find({
    collection: 'sessions',
    where: { and: [{ user: { equals: userId } }, { revokedAt: { exists: false } }, { expiresAt: { greater_than: new Date().toISOString() } }] },
    sort: '-lastSeenAt',
    limit: 100,
    depth: 0,
    overrideAccess: true,
  })
  return r.docs
}

/** Create a session; returns the raw token (cookie value) and how many old devices were signed out. */
export async function createSession(payload: Payload, userId: string | number, headers: Headers, via: Via, deviceId?: string | null) {
  const token = randomToken(32)
  const now = new Date()
  const { label, platform } = deviceLabel(headers.get('user-agent'))
  const doc = await payload.create({
    collection: 'sessions',
    overrideAccess: true,
    data: {
      user: userId,
      keyHash: sha256(token),
      deviceHash: deviceId ? keyedHash('device', deviceId) : undefined,
      label,
      platform,
      userAgent: label,
      ipHint: ipHint(clientIp(headers)),
      createdVia: via,
      rotatedAt: now.toISOString(),
      expiresAt: new Date(now.getTime() + SESSION_TTL_MS).toISOString(),
      lastSeenAt: now.toISOString(),
    } as never,
  })
  // soft device limit: keep the newest N, sign out the least recently used
  const limit = await deviceLimit(payload, userId)
  const live = await activeSessions(payload, userId)
  const extra = live.filter((s) => s.id !== doc.id).slice(Math.max(0, limit - 1))
  for (const s of extra)
    await payload.update({ collection: 'sessions', id: s.id, overrideAccess: true, data: { revokedAt: now.toISOString(), revokedReason: 'device-limit' } as never })
  return { token, sessionId: doc.id, signedOut: extra.length, cookie: sessionCookie(token) }
}

export async function revokeSessions(payload: Payload, userId: string | number, reason: string, exceptId?: string | number) {
  const live = await activeSessions(payload, userId)
  let n = 0
  for (const s of live) {
    if (exceptId !== undefined && String(s.id) === String(exceptId)) continue
    await payload.update({ collection: 'sessions', id: s.id, overrideAccess: true, data: { revokedAt: new Date().toISOString(), revokedReason: reason } as never })
    n++
  }
  return n
}

/** Look up the session behind the request cookie (no rotation). */
export async function sessionFromHeaders(payload: Payload, headers: Headers) {
  const token = readCookie(headers, cookieName()) || readCookie(headers, 'vaakya_sid') || readCookie(headers, '__Host-vaakya_sid')
  if (!token || token.length > 100) return null
  const h = sha256(token)
  const r = await payload.find({
    collection: 'sessions',
    where: { or: [{ keyHash: { equals: h } }, { prevKeyHash: { equals: h } }] },
    limit: 1,
    depth: 0,
    overrideAccess: true,
  })
  const s = r.docs[0]
  if (!s || s.revokedAt) return null
  const now = Date.now()
  if (new Date(s.expiresAt as string).getTime() < now) return null
  if (s.lastSeenAt && now - new Date(s.lastSeenAt as string).getTime() > IDLE_MS) return null
  const viaPrev = s.keyHash !== h
  if (viaPrev && now - new Date((s.rotatedAt as string) ?? 0).getTime() > ROTATE_GRACE_MS) return null
  return { session: s, viaPrev }
}

export const sessionStrategy: AuthStrategy = {
  name: 'vaakya-session',
  authenticate: async ({ headers, payload, canSetHeaders }) => {
    const found = await sessionFromHeaders(payload, headers)
    if (!found) return { user: null }
    const { session: s, viaPrev } = found
    const userId = typeof s.user === 'object' ? (s.user as { id: string | number }).id : (s.user as string | number)
    let user
    try {
      user = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
    } catch {
      return { user: null }
    }
    if (!user || user.accountStatus === 'deleted' || user.accountStatus === 'blocked-under-13') return { user: null }
    const now = Date.now()
    const data: Record<string, unknown> = {}
    let responseHeaders: Headers | undefined
    if (!viaPrev && canSetHeaders && now - new Date((s.rotatedAt as string) ?? 0).getTime() > ROTATE_MS) {
      const token = randomToken(32)
      Object.assign(data, {
        prevKeyHash: s.keyHash,
        keyHash: sha256(token),
        rotatedAt: new Date(now).toISOString(),
        expiresAt: new Date(now + SESSION_TTL_MS).toISOString(),
      })
      responseHeaders = new Headers({ 'set-cookie': sessionCookie(token) })
    }
    if (!s.lastSeenAt || now - new Date(s.lastSeenAt as string).getTime() > TOUCH_MS || Object.keys(data).length)
      data.lastSeenAt = new Date(now).toISOString()
    if (Object.keys(data).length) await payload.update({ collection: 'sessions', id: s.id, data: data as never, overrideAccess: true })
    return {
      user: { ...user, collection: 'users', _strategy: 'vaakya-session', _sid: s.id } as never,
      responseHeaders,
    }
  },
}
