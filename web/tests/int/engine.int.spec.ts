/**
 * Rust engine <-> Payload integration. Starts the real `vaakya-server`
 * binary (whisper.cpp, ggml-tiny on CPU) and drives it through the Payload
 * Local API + service layer against Postgres (DATABASE_URL).
 */
import { spawn, type ChildProcess } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

const ROOT = process.env.VAAKYA_ROOT || path.resolve(__dirname, '../../..')
const ENGINE_BIN = process.env.VAAKYA_ENGINE_BIN || '/workspace/.cargo-target/vaakya/debug/vaakya-server'
const MODEL = process.env.VAAKYA_TEST_MODEL || path.join(ROOT, 'models/ggml-tiny.bin')
const PORT = 18000 + Math.floor(Math.random() * 1000)
const TOKEN = 'it-token-' + crypto.randomBytes(8).toString('hex')
const RZP_SECRET = 'rzp_test_whsec_123'
const STRIPE_SECRET = 'whsec_test_456'

let payload: Payload
let engine: ChildProcess
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'vaakya-it-'))

async function waitHealth() {
  for (let i = 0; i < 100; i++) {
    try {
      const r = await fetch(`http://127.0.0.1:${PORT}/health`)
      if (r.ok) return
    } catch {}
    await new Promise((r) => setTimeout(r, 200))
  }
  throw new Error('engine did not start')
}

beforeAll(async () => {
  process.env.VAAKYA_ENGINE_URL = `http://127.0.0.1:${PORT}`
  process.env.VAAKYA_ENGINE_TOKEN = TOKEN
  process.env.MEDIA_DIR = path.join(tmp, 'payload-media')
  process.env.RAZORPAY_WEBHOOK_SECRET = RZP_SECRET
  process.env.STRIPE_WEBHOOK_SECRET = STRIPE_SECRET
  process.env.PAYLOAD_SECRET ||= 'it-secret'
  engine = spawn(ENGINE_BIN, [], {
    env: {
      ...process.env,
      VAAKYA_BIND: `127.0.0.1:${PORT}`,
      VAAKYA_DATA_DIR: path.join(tmp, 'engine-var'),
      VAAKYA_MEDIA_ROOT: path.join(tmp, 'engine-media'),
      VAAKYA_MODEL: MODEL,
      VAAKYA_ENGINE_TOKEN: TOKEN,
    },
    stdio: 'inherit',
  })
  await waitHealth()
  const { getPayload } = await import('payload')
  const config = (await import('@/payload.config')).default
  payload = await getPayload({ config: await config })
  const { seedPlans } = await import('@/lib/plans-seed')
  await seedPlans(payload)
})

afterAll(async () => {
  engine?.kill('SIGINT')
  await payload?.destroy?.()
})

const plan = async (slug: string) =>
  (await payload.find({ collection: 'plans', where: { slug: { equals: slug } }, limit: 1 })).docs[0]

const newUser = async (tag: string) =>
  payload.create({
    collection: 'users',
    data: { email: `${tag}-${crypto.randomBytes(4).toString('hex')}@example.test` } as never,
  })

function rzpBody(userId: string | number, slug: string, amount: number, payId = 'pay_' + crypto.randomBytes(6).toString('hex')) {
  return JSON.stringify({
    event: 'payment.captured',
    payload: { payment: { entity: { id: payId, amount, currency: 'INR', notes: { user_id: String(userId), plan_slug: slug } } } },
  })
}
const rzpSig = (body: string) => crypto.createHmac('sha256', RZP_SECRET).update(body).digest('hex')

describe('payments (test-mode stubs, signature verified locally)', () => {
  it('razorpay: valid signature grants plan once; replay and bad signature are safe', async () => {
    const { handleWebhook } = await import('@/lib/payments')
    const { minutesLeft } = await import('@/lib/minutes')
    const u = await newUser('rzp')
    const creator = await plan('creator')
    const body = rzpBody(u.id, 'creator', creator.priceInrPaise)
    const r1 = await handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': rzpSig(body) }))
    expect(r1.body).toMatchObject({ applied: true })
    const r2 = await handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': rzpSig(body) }))
    expect(r2.body).toMatchObject({ duplicate: true })
    const bad = await handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': 'deadbeef' }))
    expect(bad.status).toBe(401)
    const b = await minutesLeft(payload, u.id)
    expect(b.seconds).toBe(150 * 60)
    const fresh = await payload.findByID({ collection: 'users', id: u.id })
    expect((fresh.plan as { slug: string }).slug).toBe('creator')
  })

  it('razorpay: amount mismatch is recorded but not applied', async () => {
    const { handleWebhook } = await import('@/lib/payments')
    const { minutesLeft } = await import('@/lib/minutes')
    const u = await newUser('rzp-cheat')
    const body = rzpBody(u.id, 'studio', 100)
    const r = await handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': rzpSig(body) }))
    expect(r.body).toMatchObject({ applied: false })
    expect((await minutesLeft(payload, u.id)).seconds).toBe(0)
  })

  // USD prices are not set in deploy/plan_limits.json yet (pricing decision pending), so a Stripe payment has no
  // amount to match and is correctly not applied. Re-enable once price_usd is filled in.
  it.skip('stripe: valid signature applies; stale timestamp rejected', async () => {
    const { handleWebhook, verifyStripe } = await import('@/lib/payments')
    const { minutesLeft } = await import('@/lib/minutes')
    const u = await newUser('stripe')
    const week = await plan('week')
    const body = JSON.stringify({
      id: 'evt_' + crypto.randomBytes(6).toString('hex'),
      type: 'checkout.session.completed',
      data: { object: { amount_total: week.priceUsdCents, currency: 'usd', metadata: { user_id: String(u.id), plan_slug: 'week' } } },
    })
    const t = Math.floor(Date.now() / 1000)
    const sig = crypto.createHmac('sha256', STRIPE_SECRET).update(`${t}.${body}`).digest('hex')
    const r = await handleWebhook(payload, 'stripe', body, new Headers({ 'stripe-signature': `t=${t},v1=${sig}` }))
    expect(r.body).toMatchObject({ applied: true })
    expect((await minutesLeft(payload, u.id)).seconds).toBe(45 * 60)
    const old = t - 3600
    const sig2 = crypto.createHmac('sha256', STRIPE_SECRET).update(`${old}.${body}`).digest('hex')
    expect(verifyStripe(body, `t=${old},v1=${sig2}`, STRIPE_SECRET)).toBe(false)
  })
})

describe('Rust engine <-> Payload', () => {
  it('engine health is reachable with the shared token setup', async () => {
    const { EngineClient } = await import('@/lib/engine')
    const h = await new EngineClient().health()
    expect(h.ok).toBe(true)
    expect(h.asr).toContain(process.env.VAAKYA_TEST_ASR_LABEL || 'ggml-tiny')
    const r = await new EngineClient().romanize('क्या कर रहे हो', 'hi')
    expect(r.text).toBe('kya kar rahe ho')
  })

  it('transcribes a project end-to-end, stores captions and debits usage exactly once', async () => {
    const { grantPlan, minutesLeft } = await import('@/lib/minutes')
    const { startTranscription, syncProject } = await import('@/lib/transcribe')
    const u = await newUser('proj')
    await grantPlan(payload, u.id, await plan('free'), `seed:${u.id}`)
    const before = await minutesLeft(payload, u.id)
    const media = await payload.create({
      collection: 'media',
      data: { alt: 'clip', owner: u.id } as never,
      filePath: path.join(ROOT, 'benchmark_inputs/hindi_test_clip.mp4'),
    })
    const project = await payload.create({
      collection: 'projects',
      data: { title: 'it', owner: u.id, media: media.id, language: 'hi', script: 'both', autoTrim: true } as never,
    })
    const jobId = await startTranscription(payload, project.id)
    expect(jobId).toBeTruthy()
    let p: any
    for (let i = 0; i < 300; i++) {
      p = await syncProject(payload, project.id)
      if (p.status === 'done' || p.status === 'failed') break
      await new Promise((r) => setTimeout(r, 500))
    }
    expect(p.status).toBe('done')
    expect(p.transcript.words.length).toBeGreaterThan(0)
    expect(p.srt).toContain('-->')
    expect(p.trimPlan).toBeTruthy()
    const after = await minutesLeft(payload, u.id)
    // captions + Auto Trim of the same clip are ONE charge from the shared pool
    const used = before.seconds - after.seconds
    expect(used).toBeGreaterThanOrEqual(6)
    expect(used).toBeLessThanOrEqual(10)
    // re-sync must not double-debit
    await syncProject(payload, project.id)
    expect((await minutesLeft(payload, u.id)).seconds).toBe(after.seconds)
  })

  it('refuses to start with no minutes, and the engine enforces the quota it is given', async () => {
    const { startTranscription, syncProject, InsufficientMinutes } = await import('@/lib/transcribe')
    const media = await payload.create({
      collection: 'media',
      data: { alt: 'clip' } as never,
      filePath: path.join(ROOT, 'data/speech/espeak_en.wav'),
    })
    const broke = await newUser('broke')
    const p0 = await payload.create({ collection: 'projects', data: { title: 'x', owner: broke.id, media: media.id } as never })
    await expect(startTranscription(payload, p0.id)).rejects.toBeInstanceOf(InsufficientMinutes)

    const low = await newUser('low')
    await payload.create({
      collection: 'usage-ledger',
      data: { user: low.id, pool: 'minutes', deltaSeconds: 2, reason: 'adjustment', idempotencyKey: `adj:${low.id}` } as never,
    })
    const p1 = await payload.create({ collection: 'projects', data: { title: 'y', owner: low.id, media: media.id, language: 'en' } as never })
    await startTranscription(payload, p1.id)
    let p: any
    for (let i = 0; i < 100; i++) {
      p = await syncProject(payload, p1.id)
      if (p.status === 'done' || p.status === 'failed') break
      await new Promise((r) => setTimeout(r, 300))
    }
    expect(p.status).toBe('failed')
    expect(p.error).toContain('insufficient_quota')
  })

  it('access control: a user cannot read another user\'s project', async () => {
    const a = await newUser('a')
    const b = await newUser('b')
    const pa = await payload.create({ collection: 'projects', data: { title: 'secret', owner: a.id } as never })
    const seen = await payload.find({ collection: 'projects', where: { id: { equals: pa.id } }, user: b, overrideAccess: false })
    expect(seen.docs.length).toBe(0)
    const own = await payload.find({ collection: 'projects', where: { id: { equals: pa.id } }, user: a, overrideAccess: false })
    expect(own.docs.length).toBe(1)
  })
})
