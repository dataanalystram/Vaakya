/**
 * One test login per tier, as a real user gets it: sign-up with a password, email verified, plan paid through the
 * test-mode Razorpay webhook. For every tier: the minutes, own-key fair-use pool, plan limits and the device limit
 * (one device more than the plan allows signs out the oldest). Plus the FluxoCut-style guard: many emails on one
 * device do not each get free minutes.
 */
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`
const UA = [
  'Mozilla/5.0 (X11; Linux x86_64) Chrome/140.0',
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Safari/604.1',
  'Mozilla/5.0 (Linux; Android 15) Chrome/140.0 Mobile',
  'Mozilla/5.0 (Macintosh; Intel Mac OS X 15_0) Safari/605.1',
  'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edge/140.0',
  'Mozilla/5.0 (iPad; CPU OS 18_0 like Mac OS X) Safari/604.1',
  'Mozilla/5.0 (X11; Linux x86_64) Firefox/140.0',
  'Vaakya/1.0 (Windows) desktop',
  'Mozilla/5.0 (Linux; Android 14) Chrome/139.0 Mobile',
  'Mozilla/5.0 (X11; CrOS x86_64) Chrome/140.0',
]
const H = (i: number, ip = '203.0.113.9') => new Headers({ 'user-agent': UA[i % UA.length], 'x-forwarded-for': ip })
const PASSWORD = 'river kites over hampi'
const tokenFrom = (text: string) => decodeURIComponent(/token=([^\s]+)/.exec(text)![1])

type Limits = { id: string; kind: string; minutes: number; devices: number; byok_fair_use_min: number; storage_gb: number; max_resolution: string }
const root = process.env.VAAKYA_ROOT || path.resolve(__dirname, '../../..')
const PLANS: Limits[] = JSON.parse(fs.readFileSync(path.join(root, 'deploy/plan_limits.json'), 'utf8')).plans
const TIERS = PLANS.filter((p) => ['free', 'pass', 'sub'].includes(p.kind))

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  process.env.APP_URL = 'http://localhost:3000'
  process.env.RAZORPAY_WEBHOOK_SECRET = 'rzp_test_whsec_tiers'
  process.env.PAYMENTS_TEST_MODE = '1'
  delete process.env.TURNSTILE_SECRET
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => payload?.destroy?.())

/** Sign up and verify on `deviceId`, then pay for `slug` (unless free). Returns the user id. */
async function login(slug: string, deviceId: string) {
  const svc = await import('@/lib/auth/service')
  const { outbox } = await import('@/lib/auth/email')
  const e = email(slug)
  const r = await svc.signUp(payload, { email: e, password: PASSWORD, name: `Test ${slug}`, deviceId }, H(0))
  const userId = (r.result as { userId: number }).userId
  const mail = outbox.filter((m) => m.to === e).find((m) => m.tag === 'verify')!
  await svc.verifyEmail(payload, tokenFrom(mail.text), deviceId)
  if (slug !== 'free') {
    const { createTestOrder, simulateRazorpayPayment } = await import('@/lib/payments')
    const plan = (await payload.find({ collection: 'plans', where: { slug: { equals: slug } }, limit: 1, overrideAccess: true })).docs[0] as { priceInrPaise: number }
    const res = await simulateRazorpayPayment(payload, createTestOrder('razorpay', slug, plan.priceInrPaise, userId))
    expect(res.body).toMatchObject({ applied: true })
  }
  return { userId, email: e }
}

describe('a test login for every tier', () => {
  it('covers every sellable tier in the pricing file', () => {
    expect(TIERS.map((t) => t.id)).toEqual(['free', 'starter', 'week', 'creator', 'pro', 'studio'])
  })

  for (const tier of TIERS) {
    it(`${tier.id}: ${tier.minutes} minutes, own-key fair use ${tier.byok_fair_use_min} min, ${tier.devices} devices`, async () => {
      const { minutesLeft, poolLeft } = await import('@/lib/minutes')
      const { limitsFor } = await import('@/lib/storage')
      const svc = await import('@/lib/auth/service')
      const { activeSessions } = await import('@/lib/auth/session')
      const { userId, email: e } = await login(tier.id, `dev-${tier.id}-${crypto.randomUUID()}`)

      // plan and pools
      const lim = await limitsFor(payload, userId)
      expect(lim.slug).toBe(tier.id)
      // a verified account keeps its 10 free minutes; a paid plan adds its own on top
      const free = PLANS.find((p) => p.id === 'free')!.minutes
      expect((await minutesLeft(payload, userId)).seconds).toBe((tier.id === 'free' ? free : tier.minutes + free) * 60)
      const freeByok = PLANS.find((p) => p.id === 'free')!.byok_fair_use_min
      expect((await poolLeft(payload, userId, 'byok')).seconds).toBe((tier.id === 'free' ? freeByok : tier.byok_fair_use_min + freeByok) * 60)
      expect(lim.limits.storageGb ?? (lim.limits as never as { storage_gb: number }).storage_gb).toBe(tier.storage_gb)

      // devices: sign-up made device 1; fill the rest, then one more signs out the oldest
      for (let i = 1; i < tier.devices; i++) {
        const s = await svc.signIn(payload, { email: e, password: PASSWORD }, H(i))
        expect(s).toMatchObject({ kind: 'session', signedOut: 0 })
      }
      expect((await activeSessions(payload, userId)).length).toBe(tier.devices)
      const extra = await svc.signIn(payload, { email: e, password: PASSWORD }, H(tier.devices))
      expect(extra).toMatchObject({ kind: 'session', signedOut: 1 })
      expect((await activeSessions(payload, userId)).length).toBe(tier.devices)
    })
  }
})

describe('one device, many emails (free-minute farming)', () => {
  it(`only the first ${2} accounts on a device get free minutes; paying still works for the rest`, async () => {
    const { minutesLeft } = await import('@/lib/minutes')
    const { FREE_ACCOUNTS_PER_DEVICE } = await import('@/lib/auth/service')
    const dev = `shared-${crypto.randomUUID()}`
    const got: number[] = []
    const ids: (string | number)[] = []
    for (let i = 0; i < FREE_ACCOUNTS_PER_DEVICE + 2; i++) {
      const { userId } = await login('free', dev)
      ids.push(userId)
      got.push((await minutesLeft(payload, userId)).seconds / 60)
    }
    expect(got).toEqual([...Array(FREE_ACCOUNTS_PER_DEVICE).fill(10), 0, 0])
    const blocked = await payload.findByID({ collection: 'users', id: ids.at(-1)!, overrideAccess: true })
    expect(blocked).toMatchObject({ trialBlocked: true, trialBlockedReason: 'several free accounts on one device' })
    // a different device is unaffected
    const { userId: other } = await login('free', `fresh-${crypto.randomUUID()}`)
    expect((await minutesLeft(payload, other)).seconds).toBe(10 * 60)
  })

  it('a blocked account that pays gets its plan minutes', async () => {
    const { minutesLeft } = await import('@/lib/minutes')
    const dev = `shared-pay-${crypto.randomUUID()}`
    await login('free', dev)
    await login('free', dev)
    const { userId } = await login('creator', dev)
    // no free minutes on this device, so exactly the plan's 150
    expect((await minutesLeft(payload, userId)).seconds).toBe(150 * 60)
  })
})
