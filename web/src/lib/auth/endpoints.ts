/** /api/auth/* HTTP endpoints (Payload root endpoints). Business logic lives in service.ts. */
import type { Endpoint, PayloadRequest } from 'payload'
import { googleEnabled, startUrl, finish, OAUTH_COOKIE, clearFlowCookie, safeNext, OidcError } from './google'
import { hit, type LimitName } from './ratelimit'
import * as svc from './service'
import { activeSessions, clearCookie, clientIp, revokeSessions, sessionFromHeaders, readCookie } from './session'
import { turnstileSiteKey, verifyTurnstile } from './turnstile'
import { outbox } from './email'
import { minutesLeft } from '../minutes'

type Json = Record<string, unknown>

export async function readBody(req: PayloadRequest): Promise<Json> {
  try {
    const t = typeof req.text === 'function' ? await req.text() : ''
    return t ? (JSON.parse(t) as Json) : {}
  } catch {
    return {}
  }
}

export function reply(status: number, body: unknown, cookies: string[] = []) {
  const h = new Headers({ 'content-type': 'application/json', 'cache-control': 'no-store' })
  for (const c of cookies) h.append('set-cookie', c)
  return new Response(JSON.stringify(body), { status, headers: h })
}

function fail(e: unknown) {
  if (e instanceof svc.AuthError) return reply(e.status, { error: e.message, code: e.code, ...e.extra })
  console.error('[auth]', e)
  return reply(500, { error: 'Something went wrong. Please try again.', code: 'internal' })
}

async function limit(req: PayloadRequest, name: LimitName, subject: string) {
  const r = await hit(req.payload, name, subject)
  if (!r.ok) throw new svc.AuthError(429, 'rate-limited', `Too many attempts. Try again in ${Math.ceil(r.retryAfter / 60)} min.`, { retryAfter: r.retryAfter })
}

async function human(req: PayloadRequest, body: Json, action: string) {
  const r = await verifyTurnstile(body.turnstileToken as string, clientIp(req.headers), action)
  if (!r.ok) throw new svc.AuthError(403, 'turnstile', 'Please complete the security check and try again.', { codes: r.codes })
}

function signedInReply(r: svc.SignedIn | svc.NeedsMfa, extra: Json = {}) {
  if (r.kind === 'mfa') return reply(200, { mfaRequired: true, ticket: r.ticket, ...extra })
  return reply(200, { ok: true, isNew: r.isNew, signedOutDevices: r.signedOut, ...extra }, [r.cookie])
}

const deviceId = (b: Json, req: PayloadRequest) => (typeof b.deviceId === 'string' ? b.deviceId.slice(0, 100) : req.headers.get('x-device-id')?.slice(0, 100)) || null

function needUser(req: PayloadRequest) {
  if (!req.user) throw new svc.AuthError(401, 'signed-out', 'Please sign in.')
  return req.user as unknown as { id: string | number; email: string; _sid?: string | number } & Json
}

const ep = (method: Endpoint['method'], path: string, fn: (req: PayloadRequest) => Promise<Response>): Endpoint => ({
  method,
  path,
  handler: async (req) => {
    try {
      return await fn(req)
    } catch (e) {
      return fail(e)
    }
  },
})

export const authEndpoints: Endpoint[] = [
  ep('get', '/auth/config', async () =>
    reply(200, { turnstileSiteKey: turnstileSiteKey(), google: googleEnabled(), passwordMinLength: 10, otpDigits: 6 }),
  ),

  ep('post', '/auth/sign-up', async (req) => {
    const b = await readBody(req)
    await limit(req, 'sign-up:ip', clientIp(req.headers))
    await human(req, b, 'sign-up')
    const r = await svc.signUp(req.payload, { email: b.email, password: b.password, name: b.name, deviceId: deviceId(b, req) }, req.headers)
    if (!r.result) return reply(200, { ok: true, checkEmail: true })
    return signedInReply(r.result, { checkEmail: true })
  }),

  ep('post', '/auth/sign-in', async (req) => {
    const b = await readBody(req)
    await limit(req, 'sign-in:ip', clientIp(req.headers))
    await limit(req, 'sign-in:email', svc.normEmail(b.email))
    await human(req, b, 'sign-in')
    return signedInReply(await svc.signIn(req.payload, { email: b.email, password: b.password, deviceId: deviceId(b, req) }, req.headers))
  }),

  ep('post', '/auth/sign-out', async (req) => {
    const found = await sessionFromHeaders(req.payload, req.headers)
    if (found)
      await req.payload.update({ collection: 'sessions', id: found.session.id, overrideAccess: true, data: { revokedAt: new Date().toISOString(), revokedReason: 'user' } as never })
    return reply(200, { ok: true }, [clearCookie()])
  }),

  ep('post', '/auth/code/request', async (req) => {
    const b = await readBody(req)
    await limit(req, 'otp-send:ip', clientIp(req.headers))
    await limit(req, 'otp-send:email', svc.normEmail(b.email))
    await human(req, b, 'email-code')
    return reply(200, await svc.requestCode(req.payload, b.email, deviceId(b, req)))
  }),

  ep('post', '/auth/code/verify', async (req) => {
    const b = await readBody(req)
    await limit(req, 'otp-verify:ip', clientIp(req.headers))
    return signedInReply(await svc.verifyCode(req.payload, b.email, b.code, req.headers, deviceId(b, req)))
  }),

  ep('post', '/auth/verify-email', async (req) => {
    const b = await readBody(req)
    return reply(200, { ok: true, ...(await svc.verifyEmail(req.payload, String(b.token ?? ''), deviceId(b, req))) })
  }),

  ep('post', '/auth/verify-email/resend', async (req) => {
    const u = needUser(req)
    await limit(req, 'verify-resend:user', String(u.id))
    return reply(200, await svc.resendVerification(req.payload, u.id))
  }),

  ep('post', '/auth/password/forgot', async (req) => {
    const b = await readBody(req)
    await limit(req, 'reset:ip', clientIp(req.headers))
    await limit(req, 'reset:email', svc.normEmail(b.email))
    await human(req, b, 'reset')
    return reply(200, await svc.forgotPassword(req.payload, b.email))
  }),

  ep('post', '/auth/password/reset', async (req) => {
    const b = await readBody(req)
    await limit(req, 'reset:ip', clientIp(req.headers))
    return signedInReply(await svc.resetPassword(req.payload, String(b.token ?? ''), String(b.password ?? ''), req.headers, deviceId(b, req)))
  }),

  ep('post', '/auth/password/change', async (req) => {
    const u = needUser(req)
    const b = await readBody(req)
    return reply(200, await svc.changePassword(req.payload, u.id, String(b.current ?? ''), String(b.password ?? ''), u._sid ?? ''))
  }),

  ep('get', '/auth/google/start', async (req) => {
    if (!googleEnabled()) return reply(404, { error: 'Google sign-in is not configured.' })
    const next = new URL(req.url || 'http://x/').searchParams.get('next')
    const { url, cookie } = await startUrl(next)
    return new Response(null, { status: 302, headers: { location: url, 'set-cookie': cookie, 'cache-control': 'no-store' } })
  }),

  ep('get', '/auth/google/callback', async (req) => {
    const params = new URL(req.url || 'http://x/').searchParams
    const h = new Headers({ 'cache-control': 'no-store' })
    h.append('set-cookie', clearFlowCookie())
    try {
      const id = await finish(params, readCookie(req.headers, OAUTH_COOKIE))
      const r = await svc.googleSignIn(req.payload, id, req.headers, readCookie(req.headers, 'vaakya_device'))
      if (r.kind === 'mfa') {
        h.set('location', `/sign-in?mfa=${encodeURIComponent(r.ticket)}`)
      } else {
        h.append('set-cookie', r.cookie)
        h.set('location', r.isNew ? '/welcome' : safeNext(id.next))
      }
      return new Response(null, { status: 302, headers: h })
    } catch (e) {
      const msg = e instanceof OidcError || e instanceof svc.AuthError ? e.message : 'Google sign-in failed'
      if (!(e instanceof OidcError)) console.error('[google]', e)
      h.set('location', `/sign-in?error=${encodeURIComponent(msg)}`)
      return new Response(null, { status: 302, headers: h })
    }
  }),

  ep('post', '/auth/mfa/verify', async (req) => {
    const b = await readBody(req)
    await limit(req, 'mfa:ip', clientIp(req.headers))
    return signedInReply(await svc.mfaVerify(req.payload, String(b.ticket ?? ''), String(b.code ?? ''), req.headers))
  }),

  ep('post', '/auth/totp/setup', async (req) => reply(200, await svc.totpSetup(req.payload, needUser(req).id))),
  ep('post', '/auth/totp/enable', async (req) => {
    const b = await readBody(req)
    return reply(200, await svc.totpEnable(req.payload, needUser(req).id, String(b.code ?? '')))
  }),
  ep('post', '/auth/totp/disable', async (req) => {
    const b = await readBody(req)
    return reply(200, await svc.totpDisable(req.payload, needUser(req).id, String(b.code ?? '')))
  }),

  ep('get', '/auth/me', async (req) => {
    if (!req.user) return reply(200, { user: null })
    const u = req.user as unknown as Json & { id: string | number }
    const full = await req.payload.findByID({ collection: 'users', id: u.id, depth: 1, overrideAccess: true, showHiddenFields: true })
    const plan = full.plan as Json | null
    const minutes = await minutesLeft(req.payload, u.id)
    return reply(200, {
      user: {
        id: full.id,
        email: full.email,
        name: full.name ?? null,
        role: full.role,
        emailVerified: Boolean(full.emailVerifiedAt),
        hasPassword: Boolean(full.passwordHash),
        google: Boolean(full.googleSub),
        totpEnabled: Boolean(full.totpEnabled),
        onboarded: Boolean(full.onboardedAt),
        tourDone: Boolean(full.tourDoneAt),
        accountStatus: full.accountStatus,
        preferences: full.preferences ?? {},
        plan: plan ? { slug: plan.slug, name: plan.name, devices: plan.devices, maxHeight: plan.maxHeight, maxFps: plan.maxFps } : { slug: 'free', name: 'Free', devices: 2, maxHeight: 1080, maxFps: 30 },
        planExpiresAt: full.planExpiresAt ?? null,
      },
      minutes,
    })
  }),

  ep('get', '/auth/sessions', async (req) => {
    const u = needUser(req)
    const list = await activeSessions(req.payload, u.id)
    return reply(200, {
      sessions: list.map((s) => ({ id: s.id, label: s.label, platform: s.platform, ipHint: s.ipHint, createdAt: s.createdAt, lastSeenAt: s.lastSeenAt, current: String(s.id) === String(u._sid) })),
    })
  }),

  ep('post', '/auth/sessions/:id/revoke', async (req) => {
    const u = needUser(req)
    const id = req.routeParams?.id as string
    const list = await activeSessions(req.payload, u.id)
    const s = list.find((x) => String(x.id) === String(id))
    if (!s) return reply(404, { error: 'No such device.' })
    await req.payload.update({ collection: 'sessions', id: s.id, overrideAccess: true, data: { revokedAt: new Date().toISOString(), revokedReason: 'user' } as never })
    return reply(200, { ok: true }, String(s.id) === String(u._sid) ? [clearCookie()] : [])
  }),

  ep('post', '/auth/sessions/revoke-others', async (req) => {
    const u = needUser(req)
    return reply(200, { ok: true, signedOut: await revokeSessions(req.payload, u.id, 'other-devices', u._sid) })
  }),

  // Test/dev only: read the console email adapter's outbox (never in production).
  ep('get', '/dev/outbox', async (req) => {
    if (process.env.NODE_ENV === 'production' || process.env.DEV_OUTBOX !== '1') return reply(404, { error: 'not found' })
    const to = new URL(req.url || 'http://x/').searchParams.get('to')?.toLowerCase()
    return reply(200, { messages: outbox.filter((m) => !to || m.to === to).slice(-20) })
  }),
]
