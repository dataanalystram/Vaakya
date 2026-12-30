/**
 * Account-level endpoints: "get to know you" survey (consent, minors), data export & deletion
 * (DPDP Act 2023 / GDPR), admin analytics with k-anonymity, personal API keys (MCP), uploads,
 * the music library, preferences/tour flags and global search.
 */
import type { Payload, PayloadRequest } from 'payload'
import crypto from 'node:crypto'
import { readBody, reply } from '../auth/endpoints'
import { hit } from '../auth/ratelimit'
import { sha256 } from '../auth/crypto'
import { revokeSessions } from '../auth/session'
import { AGE_BANDS, CONSENT_VERSION, FOLLOWERS, GENDERS, HEARD_FROM, MAKES, ROLES } from '../../collections/UserProfiles'
import { abortUpload, completeUpload, createUpload, partUrls, putPart, uploadStatus, UploadError } from '../uploads'
import { storageSummary, limitsFor } from '../storage'
import { minutesLeft, poolLeft } from '../minutes'
import { EngineClient } from '../engine'
import { HttpError, userOf, wrap } from './http'
import { MUSIC_LIBRARY } from './music'

export const LANGS = ['hi', 'en', 'bn', 'mr', 'te', 'ta', 'gu', 'kn', 'ml', 'pa', 'or', 'as', 'ur', 'ne', 'sa', 'sd'] as const
export const K_MIN = 10

const pick = <T extends readonly string[]>(v: unknown, allowed: T) => (typeof v === 'string' && (allowed as readonly string[]).includes(v) ? v : undefined)

async function profileOf(payload: Payload, userId: string | number) {
  const r = await payload.find({ collection: 'user-profiles', where: { user: { equals: userId } }, limit: 1, depth: 0, overrideAccess: true })
  return r.docs[0] as (Record<string, any> & { id: string | number }) | undefined
}

/** Save survey answers. Rules: consent required to store anything optional; under-13 blocked;
 *  13–17 store only after guardian confirmation and never for profiling. */
export async function saveProfile(payload: Payload, userId: string | number, b: Record<string, any>) {
  const ageBand = pick(b.ageBand, AGE_BANDS)
  if (ageBand === 'under-13') {
    await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { accountStatus: 'blocked-under-13' } })
    await revokeSessions(payload, userId, 'admin')
    const p = await profileOf(payload, userId)
    if (p) await payload.delete({ collection: 'user-profiles', id: p.id, overrideAccess: true })
    return { blocked: true, message: 'Vaakya is for people aged 13 and over. We have closed this account and deleted your answers.' }
  }
  const skipped = Boolean(b.skip)
  const consent = b.consent === true
  const minor = ageBand === '13-17'
  const guardian = b.guardianConsent === true
  const data: Record<string, unknown> = { user: userId, skipped, completedSteps: Math.max(0, Math.min(6, Number(b.completedSteps) || 0)) }
  if (!skipped && consent && (!minor || guardian)) {
    Object.assign(data, {
      ageBand,
      gender: pick(b.gender, GENDERS),
      genderSelfDescribe: b.gender === 'self-describe' && typeof b.genderSelfDescribe === 'string' ? b.genderSelfDescribe.slice(0, 40) : null,
      role: pick(b.role, ROLES),
      makes: Array.isArray(b.makes) ? b.makes.filter((m: unknown) => (MAKES as readonly string[]).includes(String(m))) : [],
      languages: Array.isArray(b.languages) ? b.languages.filter((l: unknown) => (LANGS as readonly string[]).includes(String(l))).slice(0, 8) : [],
      heardFrom: pick(b.heardFrom, HEARD_FROM),
      followerRange: pick(b.followerRange, FOLLOWERS),
      consentVersion: CONSENT_VERSION,
      consentedAt: new Date().toISOString(),
      // minors: personalisation only, never aggregate analytics/profiling
      purposes: minor ? ['personalisation'] : ['personalisation', 'aggregate-analytics'],
      guardianConsentAt: minor ? new Date().toISOString() : null,
    })
  } else if (minor && !guardian) {
    Object.assign(data, { ageBand: '13-17', consentVersion: null, consentedAt: null, purposes: [] })
    await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { accountStatus: 'minor-pending-consent' } })
  }
  const existing = await profileOf(payload, userId)
  const doc = existing
    ? await payload.update({ collection: 'user-profiles', id: existing.id, data: data as never, overrideAccess: true })
    : await payload.create({ collection: 'user-profiles', data: data as never, overrideAccess: true })
  if (!(minor && !guardian)) {
    const prefs: Record<string, unknown> = {}
    const langs = (doc.languages as string[] | null) ?? []
    if (langs[0]) prefs.language = langs[0]
    if (langs[0] && langs[0] !== 'en') prefs.script = 'both'
    const u = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
    await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { onboardedAt: new Date().toISOString(), ...(minor ? { accountStatus: 'active' } : {}), preferences: { ...((u.preferences as object) ?? {}), ...prefs } as never } })
  }
  return { profile: doc, guardianRequired: minor && !guardian }
}

/** Aggregates over consenting adults only; any cell under k is suppressed. */
export async function analytics(payload: Payload, k = K_MIN) {
  const all: Record<string, any>[] = []
  let page = 1
  for (;;) {
    const r = await payload.find({ collection: 'user-profiles', limit: 500, page, depth: 1, overrideAccess: true })
    all.push(...r.docs)
    if (!r.hasNextPage) break
    page++
  }
  const usable = all.filter((p) => ((p.purposes as string[]) ?? []).includes('aggregate-analytics') && p.ageBand !== '13-17')
  const count = (f: (p: Record<string, any>) => string[]) => {
    const m = new Map<string, number>()
    for (const p of usable) for (const v of f(p)) if (v) m.set(v, (m.get(v) ?? 0) + 1)
    let suppressed = 0
    const rows: { value: string; count: number }[] = []
    for (const [value, c] of m) {
      if (c >= k) rows.push({ value, count: c })
      else suppressed += c
    }
    rows.sort((a, b) => b.count - a.count)
    return { rows, suppressedCells: m.size - rows.length, suppressedPeople: suppressed }
  }
  const paidOf = (p: Record<string, any>) => {
    const u = p.user as { plan?: { kind?: string } | null } | null
    return u?.plan?.kind && u.plan.kind !== 'free' ? 'paid' : 'free'
  }
  return {
    k,
    respondents: usable.length >= k ? usable.length : null,
    ageBand: count((p) => [p.ageBand]),
    role: count((p) => [p.role]),
    gender: count((p) => [p.gender]),
    makes: count((p) => (p.makes as string[]) ?? []),
    language: count((p) => (p.languages as string[]) ?? []),
    heardFrom: count((p) => [p.heardFrom]),
    conversionByRole: count((p) => (p.role ? [`${p.role}:${paidOf(p)}`] : [])),
  }
}

/** Delete everything we hold about a user (keeps only legally required payment records, unlinked). */
export async function deleteAccount(payload: Payload, userId: string | number) {
  for (const collection of ['user-profiles', 'sessions', 'login-codes', 'auth-tokens', 'api-keys', 'ai-keys', 'projects', 'uploads', 'usage-ledger', 'subscriptions'] as const) {
    const field = collection === 'projects' ? 'owner' : collection === 'login-codes' ? null : 'user'
    if (!field) continue
    await payload.delete({ collection, where: { [field]: { equals: userId } }, overrideAccess: true })
  }
  const u = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  await payload.delete({ collection: 'login-codes', where: { email: { equals: u.email } }, overrideAccess: true })
  await payload.delete({ collection: 'users', id: userId, overrideAccess: true })
  return { deleted: true }
}

export async function exportData(payload: Payload, userId: string | number) {
  const u = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  const grab = async (collection: 'user-profiles' | 'projects' | 'usage-ledger' | 'subscriptions' | 'payments', field = 'user') =>
    (await payload.find({ collection, where: { [field]: { equals: userId } }, limit: 1000, depth: 0, overrideAccess: true })).docs as Record<string, any>[]
  return {
    exportedAt: new Date().toISOString(),
    account: { id: u.id, email: u.email, name: u.name, createdAt: u.createdAt, signupSource: u.signupSource, preferences: u.preferences },
    profile: (await grab('user-profiles'))[0] ?? null,
    projects: (await grab('projects', 'owner')).map((p) => ({ id: p.id, title: p.title, language: p.language, createdAt: p.createdAt, captions: p.captions, words: p.words })),
    minutes: await grab('usage-ledger'),
    subscriptions: await grab('subscriptions'),
    payments: (await grab('payments')).map((p) => ({ provider: p.provider, event: p.event, status: p.status, amountMinor: p.amountMinor, createdAt: p.createdAt })),
  }
}

// ---------------------------------------------------------------- API keys (MCP / API)
export async function createApiKey(payload: Payload, userId: string | number, name: string) {
  const prefix = crypto.randomBytes(6).toString('hex')
  const secret = crypto.randomBytes(24).toString('base64url')
  await payload.create({ collection: 'api-keys', overrideAccess: true, data: { user: userId, name: name.slice(0, 60) || 'My key', prefix, secretHash: sha256(secret) } as never })
  return { key: `vk_${prefix}_${secret}`, prefix }
}

export const accountEndpoints = [
  wrap('get', '/me/summary', async (req) => {
    const u = userOf(req)
    const [minutes, exportPool, storage, lim] = await Promise.all([minutesLeft(req.payload, u.id), poolLeft(req.payload, u.id, 'cloud-export'), storageSummary(req.payload, u.id), limitsFor(req.payload, u.id)])
    return reply(200, { minutes, cloudExport: exportPool, storage, plan: lim.slug, limits: lim.limits })
  }),
  wrap('get', '/me/profile', async (req) => reply(200, { profile: (await profileOf(req.payload, userOf(req).id)) ?? null, consentVersion: CONSENT_VERSION })),
  wrap('put', '/me/profile', async (req) => {
    const r = await saveProfile(req.payload, userOf(req).id, await readBody(req))
    return reply(200, r, r && 'blocked' in r ? ['vaakya_sid=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0'] : [])
  }),
  wrap('delete', '/me/profile', async (req) => {
    const p = await profileOf(req.payload, userOf(req).id)
    if (p) await req.payload.delete({ collection: 'user-profiles', id: p.id, overrideAccess: true })
    return reply(200, { deleted: Boolean(p) })
  }),
  wrap('patch', '/me/preferences', async (req) => {
    const u = userOf(req)
    const b = await readBody(req)
    const cur = await req.payload.findByID({ collection: 'users', id: u.id, depth: 0, overrideAccess: true })
    const allowed = ['language', 'script', 'favouriteStyles', 'favouriteFonts', 'defaultAspect', 'reduceMotion']
    const prefs = { ...((cur.preferences as object) ?? {}) } as Record<string, unknown>
    for (const k of allowed) if (k in b) prefs[k] = b[k]
    const data: Record<string, unknown> = { preferences: prefs }
    if (b.tourDone === true) data.tourDoneAt = new Date().toISOString()
    if (b.tourDone === false) data.tourDoneAt = null
    if (typeof b.name === 'string') data.name = b.name.slice(0, 80)
    await req.payload.update({ collection: 'users', id: u.id, overrideAccess: true, data: data as never })
    return reply(200, { preferences: prefs })
  }),
  wrap('get', '/me/export', async (req) => {
    const data = await exportData(req.payload, userOf(req).id)
    return new Response(JSON.stringify(data, null, 2), { headers: { 'content-type': 'application/json', 'content-disposition': 'attachment; filename="vaakya-my-data.json"' } })
  }),
  wrap('post', '/me/delete-account', async (req) => {
    const u = userOf(req)
    const b = await readBody(req)
    if (String(b.confirm ?? '').trim().toLowerCase() !== String(u.email).toLowerCase()) throw new HttpError(400, 'Type your email address to confirm.')
    await deleteAccount(req.payload, u.id)
    return reply(200, { deleted: true }, ['vaakya_sid=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0', '__Host-vaakya_sid=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0; Secure'])
  }),

  wrap('get', '/admin/analytics', async (req) => {
    const u = userOf(req)
    if (u.role !== 'admin') throw new HttpError(403, 'Admins only.')
    return reply(200, await analytics(req.payload))
  }),

  wrap('get', '/keys', async (req) => {
    const u = userOf(req)
    const r = await req.payload.find({ collection: 'api-keys', where: { and: [{ user: { equals: u.id } }, { revokedAt: { exists: false } }] }, limit: 50, depth: 0, overrideAccess: true })
    return reply(200, { keys: r.docs.map((k) => ({ id: k.id, name: k.name, prefix: k.prefix, createdAt: k.createdAt, lastUsedAt: k.lastUsedAt ?? null })) })
  }),
  wrap('post', '/keys', async (req) => {
    const u = userOf(req)
    if (!(await hit(req.payload, 'api-key:create', String(u.id))).ok) throw new HttpError(429, 'Too many keys created. Try later.')
    const { limits } = await limitsFor(req.payload, u.id)
    if (limits.mcpAccess === 'none') throw new HttpError(402, 'Your plan does not include API access.', { upgrade: true })
    const b = await readBody(req)
    return reply(201, await createApiKey(req.payload, u.id, String(b.name ?? 'Claude')))
  }),
  wrap('delete', '/keys/:id', async (req) => {
    const u = userOf(req)
    const r = await req.payload.find({ collection: 'api-keys', where: { and: [{ id: { equals: req.routeParams?.id } }, { user: { equals: u.id } }] }, limit: 1, overrideAccess: true })
    if (!r.docs[0]) throw new HttpError(404, 'Key not found.')
    await req.payload.update({ collection: 'api-keys', id: r.docs[0].id, overrideAccess: true, data: { revokedAt: new Date().toISOString() } })
    return reply(200, { revoked: true })
  }),

  // uploads
  wrap('post', '/media-uploads', async (req) => {
    const u = userOf(req)
    try {
      return reply(201, await createUpload(req.payload, u.id, await readBody(req)))
    } catch (e) {
      if (e instanceof UploadError) throw new HttpError(e.status, e.message, { code: e.code })
      throw e
    }
  }),
  wrap('get', '/media-uploads/:id', async (req) => reply(200, await uploadStatus(req.payload, userOf(req).id, String(req.routeParams?.id)).catch(upErr))),
  wrap('get', '/media-uploads/:id/part-urls', async (req) => {
    const parts = (new URL(req.url || 'http://x/').searchParams.get('parts') ?? '').split(',').map(Number)
    return reply(200, { urls: await partUrls(req.payload, userOf(req).id, String(req.routeParams?.id), parts).catch(upErr) })
  }),
  wrap('put', '/media-uploads/:id/parts/:n', async (req) => {
    const u = userOf(req)
    const buf = new Uint8Array(await (req as unknown as Request).arrayBuffer())
    return reply(200, await putPart(req.payload, u.id, String(req.routeParams?.id), Number(req.routeParams?.n), buf).catch(upErr))
  }),
  wrap('post', '/media-uploads/:id/complete', async (req) => reply(200, await completeUpload(req.payload, userOf(req).id, String(req.routeParams?.id)).catch(upErr))),
  wrap('delete', '/media-uploads/:id', async (req) => reply(200, await abortUpload(req.payload, userOf(req).id, String(req.routeParams?.id)).catch(upErr))),

  wrap('get', '/library/music', async (req) => {
    userOf(req)
    return reply(200, { tracks: MUSIC_LIBRARY })
  }),

  /** Global search: tools are client-side; this returns projects, styles and fonts. */
  wrap('get', '/search', async (req) => {
    const u = userOf(req)
    const q = (new URL(req.url || 'http://x/').searchParams.get('q') ?? '').trim().slice(0, 60)
    if (!q) return reply(200, { projects: [], styles: [], fonts: [] })
    const projects = await req.payload.find({ collection: 'projects', where: { and: [{ owner: { equals: u.id } }, { title: { like: q } }] }, limit: 8, depth: 0, overrideAccess: true })
    const e = new EngineClient()
    const [styles, fonts] = await Promise.all([e.styles(q).catch(() => ({ styles: [] as unknown[] })), e.fonts(q).catch(() => ({ fonts: [] as unknown[] }))])
    return reply(200, {
      projects: projects.docs.map((p) => ({ id: p.id, title: p.title, status: p.status })),
      styles: (styles.styles as { id: string; name: string; group_label: string }[]).slice(0, 8).map((s) => ({ id: s.id, name: s.name, group: s.group_label })),
      fonts: (fonts.fonts as { id: string; family: string; group: string }[]).slice(0, 8).map((f) => ({ id: f.id, family: f.family, group: f.group })),
    })
  }),
]

function upErr(e: unknown): never {
  if (e instanceof UploadError) throw new HttpError(e.status, e.message, { code: e.code })
  throw e
}

export type { PayloadRequest }
