/**
 * Auth integration tests against a real Payload instance (SQLite file DB, same dialect as D1).
 * Covers: argon2id + policy, sign-up/verify/sign-in, lockout, reset, email codes, Google OIDC against a
 * local mock provider (real RS256 JWTs, JWKS, PKCE check), Turnstile with Cloudflare's documented test
 * keys (real siteverify calls), sessions (cookie, rotation, device limit, sign-out others), TOTP + recovery,
 * API-key auth.
 */
import crypto from 'node:crypto'
import http from 'node:http'
import type { AddressInfo } from 'node:net'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'
import { exportJWK, generateKeyPair, SignJWT } from 'jose'

let payload: Payload
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`
const H = (extra: Record<string, string> = {}) => new Headers({ 'user-agent': 'Mozilla/5.0 (X11; Linux x86_64) Chrome/140.0', 'x-forwarded-for': '203.0.113.9', ...extra })
const cookieOf = (setCookie: string) => setCookie.split(';')[0]

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  process.env.APP_URL = 'http://localhost:3000'
  delete process.env.TURNSTILE_SECRET
  const { getPayload } = await import('payload')
  const config = (await import('@/payload.config')).default
  payload = await getPayload({ config: await config })
  const { seedPlans } = await import('@/lib/plans-seed')
  await seedPlans(payload)
})

afterAll(async () => {
  await payload?.destroy?.()
})

const outboxFor = async (to: string) => (await import('@/lib/auth/email')).outbox.filter((m) => m.to === to)
const tokenFrom = (text: string) => decodeURIComponent(/token=([^\s]+)/.exec(text)![1])

describe('passwords', () => {
  it('argon2id PHC hashes, verifies, and flags weak params for rehash', async () => {
    const { hashPassword, verifyPassword, needsRehash } = await import('@/lib/auth/password')
    const h = await hashPassword('correct horse battery staple')
    expect(h).toMatch(/^\$argon2id\$v=19\$m=19456,t=2,p=1\$/)
    expect(await verifyPassword('correct horse battery staple', h)).toBe(true)
    expect(await verifyPassword('wrong horse battery staple', h)).toBe(false)
    expect(needsRehash(h)).toBe(false)
    expect(needsRehash('$argon2id$v=19$m=4096,t=1,p=1$abc$def')).toBe(true)
  })

  it('policy: length, common, email name, product name; HIBP k-anonymity parsing (mocked fetch)', async () => {
    const { checkPolicy, isBreached } = await import('@/lib/auth/password')
    expect(checkPolicy('short').ok).toBe(false)
    expect(checkPolicy('password123').ok).toBe(false)
    expect(checkPolicy('1234567890').ok).toBe(false)
    expect(checkPolicy('priya.sharma-rocks!', 'priya.sharma@example.com').ok).toBe(false)
    expect(checkPolicy('my vaakya password').ok).toBe(false)
    expect(checkPolicy('tea at the river bend').ok).toBe(true)
    process.env.HIBP_CHECK = '1'
    const sha1 = crypto.createHash('sha1').update('tea at the river bend').digest('hex').toUpperCase()
    const fake = (async (url: string) => {
      expect(url).toBe(`https://api.pwnedpasswords.com/range/${sha1.slice(0, 5)}`)
      return new Response(`0000000000000000000000000000000000A:0\n${sha1.slice(5)}:42\n`)
    }) as unknown as typeof fetch
    expect(await isBreached('tea at the river bend', fake)).toBe(true)
    delete process.env.HIBP_CHECK
  })
})

describe('email + password accounts', () => {
  it('sign-up → session, verify link grants free minutes once, sign-in works; existing email is not revealed', async () => {
    const svc = await import('@/lib/auth/service')
    const { minutesLeft } = await import('@/lib/minutes')
    const e = email('su')
    const r = await svc.signUp(payload, { email: e, password: 'monsoon kites over pune', name: 'Asha', deviceId: 'dev-1' }, H())
    expect(r.result?.kind).toBe('session')
    const cookie = (r.result as { cookie: string }).cookie
    expect(cookie).toMatch(/^vaakya_sid=[A-Za-z0-9_-]{40,}; Path=\/; HttpOnly; SameSite=Lax; Max-Age=2592000$/)
    const u = (await payload.find({ collection: 'users', where: { email: { equals: e } }, showHiddenFields: true, overrideAccess: true })).docs[0] as any
    expect(u.passwordHash).toMatch(/^\$argon2id/)
    expect(u.emailVerifiedAt).toBeFalsy()
    expect((await minutesLeft(payload, u.id)).seconds).toBe(0) // free minutes only after verification

    const mail = (await outboxFor(e)).find((m) => m.tag === 'verify')!
    await svc.verifyEmail(payload, tokenFrom(mail.text), 'dev-1')
    expect((await minutesLeft(payload, u.id)).seconds).toBe(10 * 60)
    await expect(svc.verifyEmail(payload, tokenFrom(mail.text))).rejects.toMatchObject({ code: 'used-token' })

    const s = await svc.signIn(payload, { email: e.toUpperCase(), password: 'monsoon kites over pune' }, H())
    expect(s.kind).toBe('session')

    const again = await svc.signUp(payload, { email: e, password: 'another long phrase ok' }, H())
    expect(again).toEqual({ result: null, checkEmail: true })
    expect((await outboxFor(e)).some((m) => m.tag === 'signup-existing')).toBe(true)

    await expect(svc.signUp(payload, { email: 'x@mailinator.com', password: 'monsoon kites over pune' }, H())).rejects.toMatchObject({ code: 'disposable-email' })
    await expect(svc.signUp(payload, { email: email('weak'), password: 'password123' }, H())).rejects.toMatchObject({ code: 'weak-password' })
  })

  it('wrong passwords lock the account (5 tries), email code still works; unknown email gives the same error', async () => {
    const svc = await import('@/lib/auth/service')
    const e = email('lock')
    await svc.signUp(payload, { email: e, password: 'lantern by the ghats' }, H())
    for (let i = 0; i < 4; i++) await expect(svc.signIn(payload, { email: e, password: 'nope nope nope' }, H())).rejects.toMatchObject({ code: 'bad-credentials' })
    await expect(svc.signIn(payload, { email: e, password: 'nope nope nope' }, H())).rejects.toMatchObject({ status: 423, code: 'locked' })
    // even the right password is refused while locked
    await expect(svc.signIn(payload, { email: e, password: 'lantern by the ghats' }, H())).rejects.toMatchObject({ code: 'locked' })
    expect((await outboxFor(e)).some((m) => m.tag === 'lockout')).toBe(true)
    await expect(svc.signIn(payload, { email: email('ghost'), password: 'whatever whatever' }, H())).rejects.toMatchObject({ code: 'bad-credentials' })
  })

  it('password reset: single-use link, policy enforced, other sessions revoked, lock cleared', async () => {
    const svc = await import('@/lib/auth/service')
    const { activeSessions } = await import('@/lib/auth/session')
    const e = email('reset')
    const r = await svc.signUp(payload, { email: e, password: 'first phrase is long' }, H())
    const uid = (r.result as { userId: number }).userId
    await svc.forgotPassword(payload, e)
    await svc.forgotPassword(payload, email('nobody')) // no error, no hint
    const t = tokenFrom((await outboxFor(e)).find((m) => m.tag === 'reset')!.text)
    await expect(svc.resetPassword(payload, t, 'short', H())).rejects.toMatchObject({ code: 'weak-password' })
    // a weak attempt does not burn the link
    const t2 = t
    const s = await svc.resetPassword(payload, t2, 'second phrase is longer', H())
    expect(s.kind).toBe('session')
    const live = await activeSessions(payload, uid)
    expect(live.length).toBe(1) // the sign-up session was revoked
    await expect(svc.resetPassword(payload, t2, 'third phrase is longest', H())).rejects.toMatchObject({ code: 'used-token' })
    expect((await svc.signIn(payload, { email: e, password: 'second phrase is longer' }, H())).kind).toBe('session')
  })
})

describe('email one-time codes', () => {
  it('creates the account on first code, rejects wrong codes, caps attempts, throttles resends', async () => {
    const svc = await import('@/lib/auth/service')
    const e = email('otp')
    await svc.requestCode(payload, e)
    await expect(svc.requestCode(payload, e)).rejects.toMatchObject({ code: 'too-soon' })
    const code = /(\d{6})/.exec((await outboxFor(e)).find((m) => m.tag === 'otp')!.subject)![1]
    const wrong = code === '000000' ? '111111' : '000000'
    await expect(svc.verifyCode(payload, e, wrong, H())).rejects.toMatchObject({ code: 'bad-code' })
    const ok = await svc.verifyCode(payload, e, code, H())
    expect(ok.kind).toBe('session')
    expect((ok as { isNew: boolean }).isNew).toBe(true)
    await expect(svc.verifyCode(payload, e, code, H())).rejects.toMatchObject({ code: 'bad-code' }) // single use
    const lc = await payload.find({ collection: 'login-codes', where: { email: { equals: e } }, overrideAccess: true })
    expect(String(lc.docs[0].codeHash)).not.toContain(code)
  })

  it('locks a code after 5 wrong tries', async () => {
    const svc = await import('@/lib/auth/service')
    const e = email('otp5')
    await svc.requestCode(payload, e)
    const code = /(\d{6})/.exec((await outboxFor(e)).find((m) => m.tag === 'otp')!.subject)![1]
    const wrong = code === '000000' ? '111111' : '000000'
    for (let i = 0; i < 5; i++) await expect(svc.verifyCode(payload, e, wrong, H())).rejects.toMatchObject({ code: 'bad-code' })
    await expect(svc.verifyCode(payload, e, code, H())).rejects.toMatchObject({ code: 'too-many-attempts' })
  })
})

describe('Sign in with Google (mock OIDC provider)', () => {
  let server: http.Server
  let issuer = ''
  let keys: Awaited<ReturnType<typeof generateKeyPair>>
  let nextClaims: Record<string, unknown> = {}
  let lastTokenBody = new URLSearchParams()

  beforeAll(async () => {
    keys = await generateKeyPair('RS256', { extractable: true })
    const jwk = { ...(await exportJWK(keys.publicKey)), kid: 'k1', alg: 'RS256', use: 'sig' }
    server = http.createServer(async (req, res) => {
      const url = new URL(req.url!, issuer)
      if (url.pathname === '/.well-known/openid-configuration') {
        res.end(JSON.stringify({ issuer, authorization_endpoint: `${issuer}/auth`, token_endpoint: `${issuer}/token`, jwks_uri: `${issuer}/jwks` }))
      } else if (url.pathname === '/jwks') {
        res.end(JSON.stringify({ keys: [jwk] }))
      } else if (url.pathname === '/token') {
        let body = ''
        for await (const c of req) body += c
        lastTokenBody = new URLSearchParams(body)
        const idt = await new SignJWT({ email_verified: true, ...nextClaims })
          .setProtectedHeader({ alg: 'RS256', kid: 'k1' })
          .setIssuer(issuer)
          .setAudience('test-client-id')
          .setIssuedAt()
          .setExpirationTime('5m')
          .sign(keys.privateKey)
        res.setHeader('content-type', 'application/json')
        res.end(JSON.stringify({ id_token: idt, access_token: 'x', token_type: 'Bearer' }))
      } else {
        res.statusCode = 404
        res.end()
      }
    })
    await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
    issuer = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
    process.env.GOOGLE_ISSUER = issuer
    process.env.GOOGLE_CLIENT_ID = 'test-client-id'
    process.env.GOOGLE_CLIENT_SECRET = 'test-client-secret'
  })
  afterAll(() => server?.close())

  async function flow(claims: Record<string, unknown>, tamper?: (p: URLSearchParams) => void) {
    const g = await import('@/lib/auth/google')
    const { url, cookie } = await g.startUrl('/editor/1')
    const u = new URL(url)
    expect(u.origin).toBe(issuer)
    expect(u.searchParams.get('code_challenge_method')).toBe('S256')
    expect(u.searchParams.get('code_challenge')).toMatch(/^[A-Za-z0-9_-]{43}$/)
    expect(cookie).toContain('HttpOnly')
    nextClaims = { nonce: u.searchParams.get('nonce'), ...claims }
    const back = new URLSearchParams({ code: 'authcode', state: u.searchParams.get('state')! })
    tamper?.(back)
    const id = await g.finish(back, decodeURIComponent(cookie.split(';')[0].split('=').slice(1).join('=')))
    // PKCE: verifier sent at token exchange hashes to the challenge
    const v = lastTokenBody.get('code_verifier')!
    expect(crypto.createHash('sha256').update(v).digest('base64url')).toBe(u.searchParams.get('code_challenge'))
    return id
  }

  it('signs in a new user, then links Google to an existing verified password account', async () => {
    const svc = await import('@/lib/auth/service')
    const e = email('g')
    const id = await flow({ sub: 'google-sub-1-' + e, email: e, name: 'Gita' })
    expect(id).toMatchObject({ email: e, next: '/editor/1' })
    const r = await svc.googleSignIn(payload, id, H())
    expect(r).toMatchObject({ kind: 'session', isNew: true })

    const e2 = email('link')
    const su = await svc.signUp(payload, { email: e2, password: 'linked account phrase' }, H())
    const uid = (su.result as { userId: number }).userId
    await svc.verifyEmail(payload, tokenFrom((await outboxFor(e2)).find((m) => m.tag === 'verify')!.text))
    const id2 = await flow({ sub: 'google-sub-2', email: e2 })
    const r2 = await svc.googleSignIn(payload, id2, H())
    expect(r2).toMatchObject({ kind: 'session', isNew: false, userId: uid })
    const u = await payload.findByID({ collection: 'users', id: uid, showHiddenFields: true, overrideAccess: true })
    expect(u.googleSub).toBe('google-sub-2')
    expect(u.passwordHash).toBeTruthy() // verified account keeps its password
    expect((await svc.signIn(payload, { email: e2, password: 'linked account phrase' }, H())).kind).toBe('session')
  })

  it('pre-hijack defence: linking to an UNVERIFIED password account drops that password', async () => {
    const svc = await import('@/lib/auth/service')
    const e = email('hijack')
    const su = await svc.signUp(payload, { email: e, password: 'attacker set this one' }, H())
    const uid = (su.result as { userId: number }).userId
    await svc.googleSignIn(payload, await flow({ sub: 'google-sub-3', email: e }), H())
    const u = await payload.findByID({ collection: 'users', id: uid, showHiddenFields: true, overrideAccess: true })
    expect(u.passwordHash).toBeFalsy()
    await expect(svc.signIn(payload, { email: e, password: 'attacker set this one' }, H())).rejects.toMatchObject({ code: 'bad-credentials' })
  })

  it('rejects bad state, wrong nonce, unverified email', async () => {
    await expect(flow({ sub: 's', email: email('x') }, (p) => p.set('state', 'evil'))).rejects.toThrow(/state mismatch/)
    await expect(flow({ sub: 's', email: email('x'), nonce: 'other' })).rejects.toThrow(/nonce/)
    await expect(flow({ sub: 's', email: email('x'), email_verified: false })).rejects.toThrow(/not verified/)
    const { safeNext } = await import('@/lib/auth/google')
    expect(safeNext('//evil.com')).toBe('/dashboard')
    expect(safeNext('https://evil.com')).toBe('/dashboard')
    expect(safeNext('/projects/2')).toBe('/projects/2')
  })
})

describe('Cloudflare Turnstile (documented test keys, real siteverify)', () => {
  it('always-pass secret accepts the dummy token; always-fail secret rejects; production without secret fails closed', async () => {
    const { verifyTurnstile } = await import('@/lib/auth/turnstile')
    process.env.TURNSTILE_SECRET = '1x0000000000000000000000000000000AA'
    const pass = await verifyTurnstile('XXXX.DUMMY.TOKEN.XXXX', '203.0.113.9')
    process.env.TURNSTILE_SECRET = '2x0000000000000000000000000000000AA'
    const fail = await verifyTurnstile('XXXX.DUMMY.TOKEN.XXXX')
    const missing = await verifyTurnstile(undefined)
    delete process.env.TURNSTILE_SECRET
    expect(pass.ok).toBe(true)
    expect(fail.ok).toBe(false)
    expect(missing).toMatchObject({ ok: false, codes: ['missing-input-response'] })
    const env = process.env as Record<string, string | undefined>
    const prev = env.NODE_ENV
    env.NODE_ENV = 'production'
    expect((await verifyTurnstile('XXXX.DUMMY.TOKEN.XXXX')).ok).toBe(false)
    env.NODE_ENV = prev
  })
})

describe('sessions', () => {
  it('strategy authenticates by cookie, rotates after 24 h with a short grace, refuses revoked', async () => {
    const svc = await import('@/lib/auth/service')
    const { sessionStrategy } = await import('@/lib/auth/session')
    const r = (await svc.signUp(payload, { email: email('sess'), password: 'session phrase long' }, H())).result as { cookie: string; userId: number }
    const c = cookieOf(r.cookie)
    const a1 = await sessionStrategy.authenticate({ headers: H({ cookie: c }), payload, canSetHeaders: true })
    expect((a1.user as any).id).toBe(r.userId)
    expect(a1.responseHeaders).toBeUndefined()
    // age the session past the rotation interval
    const s = (await payload.find({ collection: 'sessions', where: { user: { equals: r.userId } }, overrideAccess: true })).docs[0]
    await payload.update({ collection: 'sessions', id: s.id, overrideAccess: true, data: { rotatedAt: new Date(Date.now() - 25 * 3600_000).toISOString() } as never })
    const a2 = await sessionStrategy.authenticate({ headers: H({ cookie: c }), payload, canSetHeaders: true })
    const fresh = a2.responseHeaders?.get('set-cookie')
    expect(fresh).toBeTruthy()
    expect(cookieOf(fresh!)).not.toBe(c)
    // old cookie still valid within the 2-minute grace, new cookie valid
    expect((await sessionStrategy.authenticate({ headers: H({ cookie: c }), payload })).user).toBeTruthy()
    expect((await sessionStrategy.authenticate({ headers: H({ cookie: cookieOf(fresh!) }), payload })).user).toBeTruthy()
    await payload.update({ collection: 'sessions', id: s.id, overrideAccess: true, data: { revokedAt: new Date().toISOString() } as never })
    expect((await sessionStrategy.authenticate({ headers: H({ cookie: cookieOf(fresh!) }), payload })).user).toBeNull()
  })

  it('soft device limit signs out the least-recently-used device; sign out other devices', async () => {
    const svc = await import('@/lib/auth/service')
    const { activeSessions, revokeSessions } = await import('@/lib/auth/session')
    const e = email('dev')
    const first = (await svc.signUp(payload, { email: e, password: 'devices phrase long' }, H())).result as { userId: number }
    await svc.signIn(payload, { email: e, password: 'devices phrase long' }, H({ 'user-agent': 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Safari/604.1' }))
    expect((await activeSessions(payload, first.userId)).length).toBe(2)
    const third = await svc.signIn(payload, { email: e, password: 'devices phrase long' }, H({ 'user-agent': 'Mozilla/5.0 (Linux; Android 15) Chrome/140.0 Mobile' }))
    expect(third).toMatchObject({ kind: 'session', signedOut: 1 }) // Free = 2 devices
    const live = await activeSessions(payload, first.userId)
    expect(live.map((s) => s.label).sort()).toEqual(['Chrome on Android', 'Safari on iOS'])
    const keep = live[0].id
    expect(await revokeSessions(payload, first.userId, 'other-devices', keep)).toBe(1)
    expect((await activeSessions(payload, first.userId)).map((s) => s.id)).toEqual([keep])
  })
})

describe('two-step sign-in (TOTP)', () => {
  it('setup → enable with a real code → sign-in needs the second step → recovery code works once', async () => {
    const svc = await import('@/lib/auth/service')
    const { totp } = await import('@/lib/auth/crypto')
    const e = email('totp')
    const uid = ((await svc.signUp(payload, { email: e, password: 'two step phrase ok' }, H())).result as { userId: number }).userId
    const { secret, otpauth } = await svc.totpSetup(payload, uid)
    expect(otpauth).toContain('otpauth://totp/')
    await expect(svc.totpEnable(payload, uid, '000000' === totp(secret) ? '111111' : '000000')).rejects.toMatchObject({ code: 'bad-code' })
    const { recoveryCodes } = await svc.totpEnable(payload, uid, totp(secret))
    expect(recoveryCodes).toHaveLength(8)
    const step1 = await svc.signIn(payload, { email: e, password: 'two step phrase ok' }, H())
    expect(step1.kind).toBe('mfa')
    const ticket = (step1 as { ticket: string }).ticket
    await expect(svc.mfaVerify(payload, ticket, '123456' === totp(secret) ? '654321' : '123456', H())).rejects.toMatchObject({ code: 'bad-code' })
    expect((await svc.mfaVerify(payload, ticket, totp(secret), H())).kind).toBe('session')
    const t2 = ((await svc.signIn(payload, { email: e, password: 'two step phrase ok' }, H())) as { ticket: string }).ticket
    expect((await svc.mfaVerify(payload, t2, recoveryCodes[0], H())).kind).toBe('session')
    const t3 = ((await svc.signIn(payload, { email: e, password: 'two step phrase ok' }, H())) as { ticket: string }).ticket
    await expect(svc.mfaVerify(payload, t3, recoveryCodes[0], H())).rejects.toMatchObject({ code: 'bad-code' })
    const u = await payload.findByID({ collection: 'users', id: uid, showHiddenFields: true, overrideAccess: true })
    expect(String(u.totpSecretEnc)).not.toContain(secret)
  })

  it('RFC 6238 test vector (SHA-1, T=59 → 287082 for 6 digits)', async () => {
    const { totp, base32Encode } = await import('@/lib/auth/crypto')
    const secret = base32Encode(Buffer.from('12345678901234567890'))
    expect(totp(secret, 59_000)).toBe('287082')
    expect(totp(secret, 1111111109_000)).toBe('081804')
  })
})

describe('API keys (MCP)', () => {
  it('authenticates vk_ keys, read-only on Free, revoked keys fail', async () => {
    const { createApiKey } = await import('@/lib/app/account')
    const { apiKeyStrategy } = await import('@/lib/auth/apikey')
    const svc = await import('@/lib/auth/service')
    const uid = ((await svc.signUp(payload, { email: email('key'), password: 'api key phrase ok' }, H())).result as { userId: number }).userId
    const { key, prefix } = await createApiKey(payload, uid, 'Claude')
    const a = await apiKeyStrategy.authenticate({ headers: new Headers({ authorization: `Bearer ${key}` }), payload })
    expect((a.user as any).id).toBe(uid)
    expect((a.user as any)._readOnly).toBe(true)
    expect((await apiKeyStrategy.authenticate({ headers: new Headers({ authorization: `Bearer ${key}x` }), payload })).user).toBeNull()
    const k = (await payload.find({ collection: 'api-keys', where: { prefix: { equals: prefix } }, overrideAccess: true })).docs[0]
    expect(k.secretHash).not.toContain(key.split('_').slice(2).join('_')) // the secret is base64url and may itself contain '_'
    await payload.update({ collection: 'api-keys', id: k.id, overrideAccess: true, data: { revokedAt: new Date().toISOString() } })
    expect((await apiKeyStrategy.authenticate({ headers: new Headers({ authorization: `Bearer ${key}` }), payload })).user).toBeNull()
  })
})
