/** Brand-font upload: plan limit (plan_limits custom_fonts), bad files refused, same file not counted twice. Fake engine. */
import crypto from 'node:crypto'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const ROOT = process.env.VAAKYA_ROOT || path.resolve(__dirname, '../../..')
const font = readFileSync(path.join(ROOT, 'fonts/bangers/Bangers-Regular.ttf'))

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => payload?.destroy?.())

async function call(user: any, method: string, p: string, body?: Uint8Array) {
  const { projectEndpoints } = await import('@/lib/app/projects')
  const ep: any = projectEndpoints.find((e: any) => e.method === method && e.path === p.replace(/\/user-[0-9a-f]+$/, '/:fid'))
  const req: any = new Request('http://x/api' + p, { method: method.toUpperCase(), body: body as never })
  Object.assign(req, { payload, user, routeParams: { fid: p.split('/').pop() } })
  const r: Response = await ep.handler(req)
  return { status: r.status, body: await r.json() }
}

describe('brand fonts', () => {
  it('respects the plan count, rejects non-fonts, dedupes the same file', async () => {
    const { EngineClient } = await import('@/lib/engine')
    let n = 0
    vi.spyOn(EngineClient.prototype, 'uploadFont').mockImplementation(async (b: Uint8Array) => ({ id: `user-${crypto.createHash('sha256').update(b).digest('hex').slice(0, 16)}`, family: `Fam${++n}` }))
    const u = await payload.create({ collection: 'users', overrideAccess: true, data: { email: `f-${crypto.randomBytes(4).toString('hex')}@example.test`, emailVerifiedAt: new Date().toISOString() } as never })
    const user = { ...u, collection: 'users' }
    const mine = await call(user, 'get', '/engine/fonts/mine')
    expect(mine.status).toBe(200)
    const max = mine.body.max
    expect(max).toBeGreaterThanOrEqual(1) // plan_limits: free custom_fonts = 1
    const bad = await call(user, 'post', '/engine/fonts/upload', new TextEncoder().encode('<html>'.repeat(400)))
    expect(bad.status).toBe(400)
    const ok = await call(user, 'post', '/engine/fonts/upload', new Uint8Array(font))
    expect(ok.status).toBe(200)
    expect(ok.body.fonts).toHaveLength(1)
    const again = await call(user, 'post', '/engine/fonts/upload', new Uint8Array(font))
    expect(again.status).toBe(200)
    expect(again.body.fonts).toHaveLength(1)
    // fill up to the limit with different files, then one more is refused
    for (let i = 1; i < max; i++) {
      const f = new Uint8Array(font); f[f.length - 1] ^= i
      expect((await call(user, 'post', '/engine/fonts/upload', f)).status).toBe(200)
    }
    const over = new Uint8Array(font); over[over.length - 2] ^= 0x55
    const r = await call(user, 'post', '/engine/fonts/upload', over)
    expect(r.status).toBe(402)
    const del = await call(user, 'delete', `/engine/fonts/mine/${ok.body.font.id}`)
    expect(del.body.fonts).toHaveLength(max - 1)
  })
})
