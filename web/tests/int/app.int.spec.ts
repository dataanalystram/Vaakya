/**
 * App integration tests (no engine needed): plans synced to deploy/plan_limits.json, test-mode
 * Razorpay payments (monthly, yearly, storage add-on), minute pools, "get to know you" survey with
 * consent / minors / under-13, data export + deletion, k-anonymous analytics, BYOK vault and key tests
 * against a mock provider server.
 */
import crypto from 'node:crypto'
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import type { AddressInfo } from 'node:net'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`
const RZP = 'rzp_test_whsec_app'

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  process.env.RAZORPAY_WEBHOOK_SECRET = RZP
  process.env.PAYMENTS_TEST_MODE = '1'
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => payload?.destroy?.())

const newUser = async (t: string) => payload.create({ collection: 'users', overrideAccess: true, data: { email: email(t), emailVerifiedAt: new Date().toISOString() } as never })
const plan = async (slug: string) => (await payload.find({ collection: 'plans', where: { slug: { equals: slug } }, limit: 1, overrideAccess: true })).docs[0] as any

describe('plans follow deploy/plan_limits.json', () => {
  it('bundled copy equals the pricing file and the seeded plans carry its numbers', async () => {
    const root = process.env.VAAKYA_ROOT || path.resolve(__dirname, '../../..')
    const deploy = JSON.parse(fs.readFileSync(path.join(root, 'deploy/plan_limits.json'), 'utf8'))
    const bundled = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../src/lib/plan-limits.json'), 'utf8'))
    expect(bundled).toEqual(deploy)
    const pro = await plan('pro')
    expect(pro).toMatchObject({ priceInrPaise: 44900, priceAppInrPaise: 59900, priceYearlyInrPaise: 449000, minutes: 420, storageGb: 50, maxHeight: 2160, devices: 5 })
    expect(await plan('studio')).toMatchObject({ priceAppInrPaise: 119900, storageGb: 100, devices: 8 })
    expect(await plan('free')).toMatchObject({ minutes: 10, storageGb: 1, retentionDays: 3, cloudExportMinutes: 0 })
    expect(await plan('storage100')).toMatchObject({ kind: 'addon', storageGb: 100, stackableMax: 4, priceInrPaise: 34900, priceAppInrPaise: 44900 })
    expect(await plan('topup-120')).toMatchObject({ kind: 'topup', minutes: 120, periodDays: null })
  })
})

describe('test-mode payments (locally signed Razorpay webhooks)', () => {
  const pay = async (userId: number | string, slug: string, period: 'monthly' | 'yearly' = 'monthly') => {
    const { createTestOrder, simulateRazorpayPayment } = await import('@/lib/payments')
    const p = await plan(slug)
    const order = createTestOrder('razorpay', slug, period === 'yearly' ? p.priceYearlyInrPaise : p.priceInrPaise, userId, period)
    return simulateRazorpayPayment(payload, order)
  }

  it('monthly Creator grants 150 pool minutes + 60 cloud-export minutes; top-up adds 120 that never expire', async () => {
    const { minutesLeft, poolLeft } = await import('@/lib/minutes')
    const u = await newUser('pay')
    expect((await pay(u.id, 'creator')).body).toMatchObject({ applied: true })
    expect((await minutesLeft(payload, u.id)).seconds).toBe(150 * 60)
    expect((await poolLeft(payload, u.id, 'cloud-export')).seconds).toBe(60 * 60)
    expect((await poolLeft(payload, u.id, 'byok')).seconds).toBe(3000 * 60)
    await pay(u.id, 'topup-120')
    const m = await minutesLeft(payload, u.id)
    expect(m.seconds).toBe(270 * 60)
    // a year later only the top-up is left
    expect((await minutesLeft(payload, u.id, new Date(Date.now() + 365 * 86400_000))).seconds).toBe(120 * 60)
  })

  it('yearly Pro: charged the yearly price, minutes arrive month by month', async () => {
    const { minutesLeft, ensureSubscriptionSlices } = await import('@/lib/minutes')
    const u = await newUser('yearly')
    expect((await pay(u.id, 'pro', 'yearly')).body).toMatchObject({ applied: true })
    expect((await minutesLeft(payload, u.id)).seconds).toBe(420 * 60)
    const later = new Date(Date.now() + 31 * 86400_000)
    expect(await ensureSubscriptionSlices(payload, u.id, later)).toBe(1)
    expect(await ensureSubscriptionSlices(payload, u.id, later)).toBe(0) // idempotent
    const sub = (await payload.find({ collection: 'subscriptions', where: { user: { equals: u.id } }, overrideAccess: true })).docs[0] as any
    expect(sub.billing).toBe('yearly')
  })

  it('wrong amount is recorded and ignored; storage add-on raises the quota by 100 GB', async () => {
    const { handleWebhook } = await import('@/lib/payments')
    const { storageSummary, GB } = await import('@/lib/storage')
    const u = await newUser('addon')
    const body = JSON.stringify({ event: 'payment.captured', payload: { payment: { entity: { id: 'pay_cheat_' + u.id, amount: 100, currency: 'INR', notes: { user_id: String(u.id), plan_slug: 'studio' } } } } })
    const sig = crypto.createHmac('sha256', RZP).update(body).digest('hex')
    expect((await handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': sig }))).body).toMatchObject({ applied: false })
    await pay(u.id, 'creator')
    expect((await storageSummary(payload, u.id)).quotaBytes).toBe(25 * GB)
    await pay(u.id, 'storage100')
    const s = await storageSummary(payload, u.id)
    expect(s).toMatchObject({ addons: 1, quotaBytes: 125 * GB, plan: 'creator' })
  })
})

describe('"get to know you" survey, consent and data rights', () => {
  it('stores answers only with consent; personalises language; export and delete work', async () => {
    const { saveProfile, exportData, deleteAccount } = await import('@/lib/app/account')
    const u = await newUser('survey')
    const r0 = (await saveProfile(payload, u.id, { ageBand: '25-34', role: 'creator', languages: ['hi', 'en'] })) as any
    expect(r0.profile.role).toBeFalsy() // no consent → nothing optional stored
    const r = (await saveProfile(payload, u.id, { consent: true, ageBand: '25-34', gender: 'woman', role: 'creator', makes: ['reels-shorts', 'bogus'], languages: ['hi', 'en', 'xx'], heardFrom: 'instagram' })) as any
    expect(r.profile).toMatchObject({ role: 'creator', ageBand: '25-34', makes: ['reels-shorts'], languages: ['hi', 'en'], purposes: ['personalisation', 'aggregate-analytics'] })
    const fresh = await payload.findByID({ collection: 'users', id: u.id, overrideAccess: true })
    expect(fresh.preferences).toMatchObject({ language: 'hi', script: 'both' })
    expect(fresh.onboardedAt).toBeTruthy()
    const dump = await exportData(payload, u.id)
    expect(dump.profile).toMatchObject({ role: 'creator' })
    await deleteAccount(payload, u.id)
    await expect(payload.findByID({ collection: 'users', id: u.id, overrideAccess: true })).rejects.toBeTruthy()
    expect((await payload.find({ collection: 'user-profiles', where: { user: { equals: u.id } }, overrideAccess: true })).docs).toHaveLength(0)
  })

  it('13–17 needs guardian confirmation and is never used for analytics; under-13 closes the account', async () => {
    const { saveProfile } = await import('@/lib/app/account')
    const teen = await newUser('teen')
    const a = (await saveProfile(payload, teen.id, { consent: true, ageBand: '13-17', role: 'student' })) as any
    expect(a.guardianRequired).toBe(true)
    expect(a.profile.role).toBeFalsy()
    expect((await payload.findByID({ collection: 'users', id: teen.id, overrideAccess: true })).accountStatus).toBe('minor-pending-consent')
    const b = (await saveProfile(payload, teen.id, { consent: true, guardianConsent: true, ageBand: '13-17', role: 'student' })) as any
    expect(b.profile).toMatchObject({ role: 'student', purposes: ['personalisation'] })
    expect((await payload.findByID({ collection: 'users', id: teen.id, overrideAccess: true })).accountStatus).toBe('active')

    const kid = await newUser('kid')
    const c = (await saveProfile(payload, kid.id, { consent: true, ageBand: 'under-13' })) as any
    expect(c.blocked).toBe(true)
    expect((await payload.findByID({ collection: 'users', id: kid.id, overrideAccess: true })).accountStatus).toBe('blocked-under-13')
  })

  it('analytics suppresses every group smaller than k = 10 and excludes minors', async () => {
    const { saveProfile, analytics } = await import('@/lib/app/account')
    const tag = crypto.randomBytes(3).toString('hex')
    for (let i = 0; i < 12; i++) await saveProfile(payload, (await newUser(`k${tag}${i}`)).id, { consent: true, ageBand: '18-24', role: 'educator', heardFrom: 'youtube' })
    for (let i = 0; i < 3; i++) await saveProfile(payload, (await newUser(`r${tag}${i}`)).id, { consent: true, ageBand: '45-plus', role: 'agency' })
    const a = await analytics(payload)
    const educators = a.role.rows.find((r) => r.value === 'educator')
    expect(educators!.count).toBeGreaterThanOrEqual(12)
    const agency = a.role.rows.find((r) => r.value === 'agency')
    if (agency) expect(agency.count).toBeGreaterThanOrEqual(10)
    for (const block of [a.ageBand, a.role, a.gender, a.makes, a.language, a.heardFrom, a.conversionByRole]) for (const r of block.rows) expect(r.count).toBeGreaterThanOrEqual(10)
    expect(a.ageBand.rows.some((r) => r.value === '13-17')).toBe(false)
  })
})

describe('Use your own AI (BYOK)', () => {
  let server: http.Server
  const seen: { path: string; auth: string | undefined }[] = []
  beforeAll(async () => {
    server = http.createServer((req, res) => {
      seen.push({ path: req.url!, auth: (req.headers.authorization || req.headers['x-goog-api-key'] || req.headers['xi-api-key']) as string })
      const good = JSON.stringify(req.headers).includes('GOODKEY')
      res.statusCode = good ? 200 : 401
      res.end(good ? '{"data":[]}' : '{"error":"bad key"}')
    })
    await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
    process.env.BYOK_MOCK_URL = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
  })
  afterAll(() => {
    server?.close()
    delete process.env.BYOK_MOCK_URL
  })

  it('envelope encryption round-trips, rejects tampering, masks keys', async () => {
    const { seal, open, mask } = await import('@/lib/byok/vault')
    const s = seal('gsk_GOODKEY_abcdefghijklmnopqrstu')
    expect(s.startsWith('env1.')).toBe(true)
    expect(s).not.toContain('GOODKEY')
    expect(open(s)).toBe('gsk_GOODKEY_abcdefghijklmnopqrstu')
    const parts = s.split('.')
    parts[2] = parts[2].slice(0, -2) + (parts[2].endsWith('A') ? 'B' : 'A') + parts[2].slice(-1)
    expect(() => open(parts.join('.'))).toThrow()
    expect(mask('gsk_GOODKEY_abcdefghijklmnopqrstu')).toBe('gsk_••••rstu')
  })

  it('test call goes to the provider endpoint with the right header; good/bad keys and format checks', async () => {
    const { testKey } = await import('@/lib/byok/endpoints')
    const { providerById } = await import('@/lib/byok/providers')
    const groq = providerById('groq')!
    expect(await testKey(groq, 'gsk_GOODKEYabcdefghijklmnopqrstuv', groq.defaultBaseUrl!)).toEqual({ status: 'ok' })
    expect(seen.at(-1)).toEqual({ path: '/groq/openai/v1/models', auth: 'Bearer gsk_GOODKEYabcdefghijklmnopqrstuv' })
    expect((await testKey(groq, 'gsk_BADKEYYabcdefghijklmnopqrstuv', groq.defaultBaseUrl!)).status).toBe('failed')
    expect((await testKey(groq, 'not-a-groq-key', groq.defaultBaseUrl!)).error).toMatch(/does not look like/)
    const gem = providerById('gemini')!
    expect((await testKey(gem, 'AIzaGOODKEY_0123456789abcdefghijklmn', gem.defaultBaseUrl!)).status).toBe('ok')
    expect(seen.at(-1)?.path).toBe('/gemini/v1beta/models')
    expect((await testKey(providerById('sarvam')!, 'sk_sarvam_0123456789abcdef', 'https://api.sarvam.ai')).status).toBe('format-ok')
    const ollama = providerById('ollama')!
    expect((await testKey(ollama, '', 'http://localhost:11434')).status).toBe('failed') // mock answers 401 without GOODKEY
  })

  it('saved keys are used only for their owner and never returned in full', async () => {
    const { seal } = await import('@/lib/byok/vault')
    const { userAsrProvider } = await import('@/lib/byok/route')
    const a = await newUser('byok-a')
    const b = await newUser('byok-b')
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: a.id, provider: 'groq', sealed: seal('gsk_GOODKEYabcdefghijklmnopqrstuv'), masked: 'gsk_••••stuv', baseUrl: 'https://api.groq.com/openai/v1', useFor: ['asr'], status: 'ok' } as never })
    expect((await userAsrProvider({ payload }, a.id))?.key).toBe('gsk_GOODKEYabcdefghijklmnopqrstuv')
    expect(await userAsrProvider({ payload }, b.id)).toBeNull()
    const asA = await payload.find({ collection: 'ai-keys', where: { user: { equals: a.id } }, user: a, overrideAccess: false }).catch(() => ({ docs: [] }))
    expect(asA.docs).toHaveLength(0) // users can't read the collection directly
    const asAdmin = await payload.find({ collection: 'ai-keys', where: { user: { equals: a.id } }, overrideAccess: true })
    expect((asAdmin.docs[0] as any).sealed).toBeUndefined() // hidden field never leaves without showHiddenFields
  })
})
