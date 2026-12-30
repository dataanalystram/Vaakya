/**
 * Export honours Auto Trim: the render endpoint applies the project's ACTIVE trimPlan cuts to the
 * timeline it sends to the engine (video clip split into kept spans, captions dropped/re-timed like
 * TrimPlan::retime_words), leaves the saved timeline in source time, and skips trimming when no cut is
 * active or the caller sends applyTrim:false. The engine is a local mock HTTP server that records bodies.
 */
import crypto from 'node:crypto'
import http from 'node:http'
import type { AddressInfo } from 'node:net'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
let server: http.Server
const bodies: any[] = []
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  process.env.RAZORPAY_WEBHOOK_SECRET = 'rzp_test_whsec_app'
  process.env.PAYMENTS_TEST_MODE = '1'
  server = http.createServer((req, res) => {
    let b = ''
    req.on('data', (c) => (b += c))
    req.on('end', () => {
      if (req.url === '/v1/timeline/renders') {
        bodies.push(JSON.parse(b))
        res.setHeader('content-type', 'application/json')
        res.end(JSON.stringify({ id: `r-${bodies.length}`, status: 'queued' }))
      } else {
        res.statusCode = 404
        res.end('{}')
      }
    })
  })
  await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
  process.env.VAAKYA_ENGINE_URL = `http://127.0.0.1:${(server.address() as AddressInfo).port}`
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => {
  server?.close()
  await payload?.destroy?.()
})

async function call(method: string, path: string, user: any, routeParams: Record<string, string>, body?: unknown) {
  const { endpoints } = await import('@/lib/endpoints')
  const ep = endpoints.find((e) => e.method === method && e.path === path)!
  const req: any = { payload, user, headers: new Headers({ 'content-type': 'application/json' }), url: `http://x/api${path}`, routeParams, json: async () => body ?? {}, text: async () => JSON.stringify(body ?? {}) }
  const res = (await ep.handler(req)) as Response
  return { status: res.status, body: await res.json() }
}

const W = (text: string, start: number, end: number) => ({ text, start, end })
const words = [W('hello', 0.5, 1.0), W('um', 1.2, 1.5), W('world', 2.0, 2.5), W('this', 6.0, 6.4), W('is', 6.5, 6.7), W('fine', 6.8, 7.2)]
// cut 1: filler "um" (1.1–1.6), cut 2: long pause 3.0–5.5 (active), cut 3: restored (inactive) 6.45–6.75
const plan = {
  duration: 8,
  cuts: [
    { id: 1, start: 1.1, end: 1.6, reason: 'filler', words: [1], detail: 'um', confidence: 0.9, active: true },
    { id: 2, start: 3.0, end: 5.5, reason: 'pause', words: [], detail: 'pause', confidence: 0.9, active: true },
    { id: 3, start: 6.45, end: 6.75, reason: 'filler', words: [4], detail: 'is', confidence: 0.4, active: false },
  ],
}

describe('export timeline honours Auto Trim (trimPlan)', () => {
  it('pure helpers match the engine: keep segments, map_time, retime_words', async () => {
    const { keepSegments, mapTime, retimeWords, outputDuration, planOf } = await import('@/lib/app/trim')
    const p = planOf({ plan })! // engine wrapper shape is accepted too
    expect(keepSegments(p)).toEqual([{ start: 0, end: 1.1 }, { start: 1.6, end: 3.0 }, { start: 5.5, end: 8 }])
    expect(mapTime(p, 1.3)).toBeNull()
    expect(mapTime(p, 2.0)).toBeCloseTo(1.5)
    expect(mapTime(p, 6.0)).toBeCloseTo(3.0)
    expect(outputDuration(p)).toBeCloseTo(5.0)
    const r = retimeWords(p, words)
    expect(r.map((w) => w.text)).toEqual(['hello', 'world', 'this', 'is', 'fine'])
    expect(r[1].start).toBeCloseTo(1.5)
    expect(r[2].start).toBeCloseTo(3.0)
  })

  it('render sends the trimmed timeline; saved timeline stays untrimmed; applyTrim:false and no active cuts skip it', async () => {
    const u: any = await payload.create({ collection: 'users', overrideAccess: true, data: { email: email('trim'), emailVerifiedAt: new Date().toISOString() } as never })
    const { createTestOrder, simulateRazorpayPayment } = await import('@/lib/payments')
    const creator: any = (await payload.find({ collection: 'plans', where: { slug: { equals: 'creator' } }, limit: 1, overrideAccess: true })).docs[0]
    await simulateRazorpayPayment(payload, createTestOrder('razorpay', 'creator', creator.priceInrPaise, u.id, 'monthly'))
    const user = await payload.findByID({ collection: 'users', id: u.id, depth: 1, overrideAccess: true })
    const proj: any = await payload.create({ collection: 'projects', overrideAccess: true, data: { title: 'Trim', owner: u.id, language: 'en', engineMediaPath: 'u/src.mp4', words, durationSec: 8, trimPlan: plan, autoTrim: true } as never })

    const ex = { container: 'mp4', codec: 'h264', resolution: 1080, fps: 30, quality: 'standard' }
    const r1 = await call('post', '/engine/projects/:id/render', user, { id: String(proj.id) }, { export: ex })
    expect(r1.status).toBe(202)
    expect(r1.body).toMatchObject({ trimmed: true })
    expect(r1.body.outputDuration).toBeCloseTo(5.0)
    const sent = bodies.at(-1)
    const video = sent.timeline.tracks.find((t: any) => t.kind === 'video')
    expect(video.clips.map((c: any) => [c.src, c.in, c.out])).toEqual([
      ['u/src.mp4', 0, 1.1],
      ['u/src.mp4', 1.6, 3.0],
      ['u/src.mp4', 5.5, 8],
    ])
    const cap = sent.timeline.tracks.find((t: any) => t.kind === 'caption').caption.words
    expect(cap.map((w: any) => w.text)).toEqual(['hello', 'world', 'this', 'is', 'fine'])
    expect(cap.at(-1).end).toBeCloseTo(4.2)
    // the saved timeline is still in source time, so toggling cuts later re-trims correctly
    const saved: any = await payload.findByID({ collection: 'projects', id: proj.id, overrideAccess: true })
    expect(saved.timeline.tracks.find((t: any) => t.kind === 'video').clips).toHaveLength(1)
    expect(saved.timeline.tracks.find((t: any) => t.kind === 'caption').caption.words).toHaveLength(6)
    expect(saved.renders[0]).toMatchObject({ trimmed: true })

    const r2 = await call('post', '/engine/projects/:id/render', user, { id: String(proj.id) }, { export: ex, applyTrim: false })
    expect(r2.body.trimmed).toBe(false)
    expect(bodies.at(-1).timeline.tracks.find((t: any) => t.kind === 'video').clips).toHaveLength(1)

    // every cut restored → nothing to trim
    await payload.update({ collection: 'projects', id: proj.id, overrideAccess: true, data: { trimPlan: { ...plan, cuts: plan.cuts.map((c) => ({ ...c, active: false })) } } as never })
    const r3 = await call('post', '/engine/projects/:id/render', user, { id: String(proj.id) }, { export: ex })
    expect(r3.body.trimmed).toBe(false)
    expect(bodies.at(-1).timeline.tracks.find((t: any) => t.kind === 'caption').caption.words).toHaveLength(6)
  })
})
