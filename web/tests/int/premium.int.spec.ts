/**
 * "Best accuracy" on Vaakya's own ElevenLabs key: off until VAAKYA_PREMIUM_ELEVENLABS_KEY is set, then the job goes to
 * ElevenLabs Scribe with the quota halved, and the finished job is charged 2× from the user's minutes.
 * Uses a fake engine client (no network, no spend).
 */
import crypto from 'node:crypto'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  delete process.env.VAAKYA_PREMIUM_ELEVENLABS_KEY
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => {
  delete process.env.VAAKYA_PREMIUM_ELEVENLABS_KEY
  await payload?.destroy?.()
})

async function userWithMinutes(min: number) {
  const u = await payload.create({ collection: 'users', overrideAccess: true, data: { email: email('prem'), emailVerifiedAt: new Date().toISOString() } as never })
  const { grantMinutes } = await import('@/lib/minutes')
  await grantMinutes(payload, u.id, min, `seed:${u.id}`)
  const p = await payload.create({ collection: 'projects', overrideAccess: true, data: { title: 'p', owner: u.id, language: 'te', script: 'roman', engineMediaPath: 'media/x.wav' } as never })
  return { u, p }
}

function fakeEngine() {
  const calls: any[] = []
  return {
    calls,
    createJob: async (r: unknown) => {
      calls.push(r)
      return { id: `job-${calls.length}`, status: 'queued' }
    },
    uploadFile: async () => 'media/x.wav',
    getJob: async (id: string) => ({
      id,
      status: 'done',
      result: { transcript: { words: [{ text: 'hello', start: 0, end: 1 }] }, cues: [], usage: [{ job_id: id, account: 'a', meter: 'caption_seconds', seconds: 60, billed_seconds: 60 }], warnings: [], timings: {} },
    }),
  } as any
}

describe('best accuracy (hosted ElevenLabs key)', () => {
  it('is off without the operator key: clear error, nothing queued', async () => {
    const { startTranscription } = await import('@/lib/transcribe')
    const { premiumAvailable, PremiumUnavailable } = await import('@/lib/premium')
    expect(premiumAvailable()).toBe(false)
    const { p } = await userWithMinutes(10)
    const eng = fakeEngine()
    await expect(startTranscription(payload, p.id, eng, undefined, 'best')).rejects.toBeInstanceOf(PremiumUnavailable)
    expect(eng.calls).toHaveLength(0)
  })

  it('with the key: sends ElevenLabs Scribe, halves the quota, charges 2× on completion', async () => {
    process.env.VAAKYA_PREMIUM_ELEVENLABS_KEY = 'sk_test_premium_placeholder'
    const { startTranscription, syncProject } = await import('@/lib/transcribe')
    const { minutesLeft } = await import('@/lib/minutes')
    const { u, p } = await userWithMinutes(10)
    const eng = fakeEngine()
    await startTranscription(payload, p.id, eng, undefined, 'best')
    const req = eng.calls[0]
    expect(req.provider).toMatchObject({ kind: 'elevenlabs', base_url: 'https://api.elevenlabs.io/v1', model: 'scribe_v2' })
    expect(req.quota.caption_seconds).toBe(300) // 10 min left -> 5 min of premium audio
    const after = await payload.findByID({ collection: 'projects', id: p.id, overrideAccess: true })
    expect(after.asrProvider).toBe('vaakya:premium')
    expect(JSON.stringify(after)).not.toContain('sk_test_premium_placeholder')
    await syncProject(payload, p.id, eng)
    expect((await minutesLeft(payload, u.id)).seconds).toBe(600 - 120) // 60 s of audio = 120 s of minutes
  })

  it('standard quality never uses the hosted key', async () => {
    process.env.VAAKYA_PREMIUM_ELEVENLABS_KEY = 'sk_test_premium_placeholder'
    const { startTranscription } = await import('@/lib/transcribe')
    const { p } = await userWithMinutes(10)
    const eng = fakeEngine()
    await startTranscription(payload, p.id, eng)
    expect(eng.calls[0].provider).toBeUndefined()
    expect(eng.calls[0].quota.caption_seconds).toBe(600)
  })
})
