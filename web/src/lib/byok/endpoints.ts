/** /api/byok — Use your own AI: list providers, save/delete keys, test a key server-side. */
import type { PayloadRequest } from 'payload'
import { reply, readBody } from '../auth/endpoints'
import { hit } from '../auth/ratelimit'
import { HttpError, userOf, wrap } from '../app/http'
import { catalogue, providerById, type Provider } from './providers'
import { mask, open, seal } from './vault'

async function mine(req: PayloadRequest, provider?: string) {
  const u = userOf(req)
  const r = await req.payload.find({
    collection: 'ai-keys',
    where: { and: [{ user: { equals: u.id } }, ...(provider ? [{ provider: { equals: provider } }] : [])] },
    limit: 50,
    depth: 0,
    overrideAccess: true,
    showHiddenFields: true,
  })
  return r.docs as (Record<string, any> & { id: string | number })[]
}

const view = (d: Record<string, any>) => ({ provider: d.provider, masked: d.masked ?? null, baseUrl: d.baseUrl ?? null, model: d.model ?? null, useFor: d.useFor ?? [], status: d.status, lastTestedAt: d.lastTestedAt ?? null, lastError: d.lastError ?? null })

function validBase(p: Provider, raw: unknown): string {
  const base = String(raw || p.defaultBaseUrl || '').trim().replace(/\/+$/, '')
  let u: URL
  try {
    u = new URL(base)
  } catch {
    throw new HttpError(400, 'That address is not a valid URL.')
  }
  if (!['http:', 'https:'].includes(u.protocol)) throw new HttpError(400, 'Use an http(s) address.')
  if (!p.local && u.protocol !== 'https:') throw new HttpError(400, 'Cloud providers must use https.')
  return base
}

/** One cheap read-only request. BYOK_MOCK_URL redirects every provider to a mock (tests). */
export async function testKey(p: Provider, key: string, base: string): Promise<{ status: 'ok' | 'failed' | 'format-ok'; error?: string }> {
  if (p.keyPattern && key && !p.keyPattern.test(key)) return { status: 'failed', error: 'This does not look like a key from this provider. Check you copied all of it.' }
  if (!p.test) return { status: key.length >= 16 ? 'format-ok' : 'failed', error: key.length >= 16 ? undefined : 'Key looks too short.' }
  const mock = process.env.BYOK_MOCK_URL
  const url = mock ? `${mock.replace(/\/$/, '')}/${p.id}${new URL(p.test.url(base, key)).pathname}` : p.test.url(base, key)
  try {
    const r = await fetch(url, { method: p.test.method, headers: p.test.headers(key), signal: AbortSignal.timeout(8000) })
    if (r.ok) return { status: 'ok' }
    if (r.status === 401 || r.status === 403) return { status: 'failed', error: 'The provider rejected this key.' }
    if (r.status === 429) return { status: 'failed', error: 'The provider says you are rate-limited or out of credit.' }
    return { status: 'failed', error: `The provider answered ${r.status}.` }
  } catch (e) {
    return { status: 'failed', error: p.local ? 'Could not reach that address. Is the app running and reachable from the server?' : `Could not reach the provider (${(e as Error).name}).` }
  }
}

export const byokEndpoints = [
  wrap('get', '/byok', async (req) => {
    userOf(req)
    return reply(200, { providers: catalogue(), keys: (await mine(req)).map(view) })
  }),
  wrap('put', '/byok/:provider', async (req) => {
    const u = userOf(req)
    const p = providerById(String(req.routeParams?.provider))
    if (!p) throw new HttpError(404, 'Unknown provider.')
    const b = await readBody(req)
    const key = String(b.key ?? '').trim()
    if (p.needsKey && !key) throw new HttpError(400, 'Paste your key first.')
    if (key.length > 400) throw new HttpError(400, 'Key is too long.')
    const baseUrl = validBase(p, b.baseUrl)
    const useFor = (Array.isArray(b.useFor) ? b.useFor : p.kinds).filter((k: string) => p.kinds.includes(k as never))
    const data = { user: u.id, provider: p.id, baseUrl, model: typeof b.model === 'string' ? b.model.slice(0, 80) : null, useFor, status: 'untested', lastError: null, ...(key ? { sealed: seal(key), masked: mask(key) } : {}) }
    const existing = (await mine(req, p.id))[0]
    const doc = existing
      ? await req.payload.update({ collection: 'ai-keys', id: existing.id, data: data as never, overrideAccess: true })
      : await req.payload.create({ collection: 'ai-keys', data: data as never, overrideAccess: true })
    return reply(200, { key: view(doc as never) })
  }),
  wrap('delete', '/byok/:provider', async (req) => {
    const rows = await mine(req, String(req.routeParams?.provider))
    for (const r of rows) await req.payload.delete({ collection: 'ai-keys', id: r.id, overrideAccess: true })
    return reply(200, { deleted: rows.length })
  }),
  wrap('post', '/byok/:provider/test', async (req) => {
    const u = userOf(req)
    const p = providerById(String(req.routeParams?.provider))
    if (!p) throw new HttpError(404, 'Unknown provider.')
    const lim = await hit(req.payload, 'byok-test:user', String(u.id))
    if (!lim.ok) throw new HttpError(429, 'Too many tests. Try again in a few minutes.')
    const row = (await mine(req, p.id))[0]
    if (!row) throw new HttpError(404, 'Save the key first.')
    const key = row.sealed ? open(row.sealed) : ''
    const r = await testKey(p, key, row.baseUrl || p.defaultBaseUrl || '')
    const doc = await req.payload.update({ collection: 'ai-keys', id: row.id, overrideAccess: true, data: { status: r.status, lastError: r.error ?? null, lastTestedAt: new Date().toISOString() } as never })
    return reply(200, { key: view(doc as never) })
  }),
]

