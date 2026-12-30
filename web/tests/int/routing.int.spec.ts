/**
 * Language & AI routing profile: validation in the engine's JSON shape, per-cell PATCH semantics
 * (built-in = no rule), matching order language → group → '*', key requirements, the users field
 * being closed to direct REST writes, and transcribe routing picking the user's per-language key.
 */
import crypto from 'node:crypto'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Payload } from 'payload'

let payload: Payload
const email = (t: string) => `${t}-${crypto.randomBytes(4).toString('hex')}@example.test`

beforeAll(async () => {
  process.env.PAYLOAD_SECRET ||= 'it-secret-0123456789'
  const { getPayload } = await import('payload')
  payload = await getPayload({ config: await (await import('@/payload.config')).default })
  await (await import('@/lib/plans-seed')).seedPlans(payload)
})
afterAll(async () => payload?.destroy?.())

const newUser = async (t: string) => payload.create({ collection: 'users', overrideAccess: true, data: { email: email(t), emailVerifiedAt: new Date().toISOString() } as never })

/** Call a Payload custom endpoint handler directly as `user`. */
async function call(method: string, path: string, user: any, body?: unknown) {
  const { endpoints } = await import('@/lib/endpoints')
  const ep = endpoints.find((e) => e.method === method && e.path === path)!
  const req: any = {
    payload,
    user,
    headers: new Headers({ 'content-type': 'application/json' }),
    url: `http://x/api${path}`,
    routeParams: {},
    json: async () => body ?? {},
    text: async () => JSON.stringify(body ?? {}),
  }
  const res = (await ep.handler(req)) as Response
  return { status: res.status, body: await res.json() }
}

describe('routing profile (lib/routing.ts)', () => {
  it('normalises to the engine shape and rejects unknown languages, tasks, providers and wrong kinds', async () => {
    const { normalizeProfile, RoutingError } = await import('@/lib/routing')
    const p = normalizeProfile({ rules: [{ language: 'TA', task: 'transcribe', chain: [{ type: 'byok', provider: 'groq' }] }, { language: 'ta', task: 'transcribe', chain: [{ type: 'byok', provider: 'sarvam', model: ' saarika ' }] }] })
    expect(p).toEqual({ version: 1, rules: [{ language: 'ta', task: 'transcribe', chain: [{ type: 'byok', provider: 'sarvam', model: 'saarika' }] }] })
    expect(() => normalizeProfile({ rules: [{ language: 'xx', task: 'transcribe', chain: [] }] })).toThrow(RoutingError)
    expect(() => normalizeProfile({ rules: [{ language: 'hi', task: 'dance', chain: [] }] })).toThrow(/Unknown task/)
    expect(() => normalizeProfile({ rules: [{ language: 'hi', task: 'transcribe', chain: [{ type: 'byok', provider: 'nope' }] }] })).toThrow(/Unknown provider/)
    // Anthropic is LLM-only: can't transcribe; Deepgram is ASR-only: can't translate
    expect(() => normalizeProfile({ rules: [{ language: 'hi', task: 'transcribe', chain: [{ type: 'byok', provider: 'anthropic' }] }] })).toThrow(/can't do/)
    expect(() => normalizeProfile({ rules: [{ language: 'hi', task: 'translate', chain: [{ type: 'byok', provider: 'deepgram' }] }] })).toThrow(/can't do/)
    expect(normalizeProfile({ rules: [{ language: 'indic', task: 'transliterate_roman', chain: [{ type: 'builtin', engine: 'vaakya_translit' }] }] }).rules).toHaveLength(1)
  })

  it('matches language → group → * like the engine; built-in means no rule', async () => {
    const { setChoice, byokProviderFor, userRuleFor, EMPTY_PROFILE, builtinFor } = await import('@/lib/routing')
    let p = setChoice(EMPTY_PROFILE, '*', 'transcribe', 'openai')
    p = setChoice(p, 'indic', 'transcribe', 'sarvam')
    p = setChoice(p, 'ta', 'transcribe', 'groq')
    expect(byokProviderFor(p, 'ta', 'transcribe')).toBe('groq')
    expect(byokProviderFor(p, 'hi', 'transcribe')).toBe('sarvam')
    expect(userRuleFor(p, 'hi', 'transcribe')?.matched).toBe('indic')
    expect(byokProviderFor(p, 'fr', 'transcribe')).toBe('openai')
    expect(byokProviderFor(p, null, 'transcribe')).toBe('openai')
    p = setChoice(p, 'ta', 'transcribe', 'builtin')
    expect(p.rules.some((r) => r.language === 'ta')).toBe(false)
    expect(byokProviderFor(p, 'ta', 'transcribe')).toBe('sarvam')
    expect(builtinFor('ta', 'transcribe').engines).toEqual(['indic_conformer', 'whisper'])
    expect(builtinFor('fr', 'transliterate_roman').engines).toEqual([])
    expect(builtinFor('hi', 'transliterate_roman').engines).toEqual(['vaakya_translit']) // Apex is opt-in (ASR_INDIC_SUMMARY.md §2)
  })
})

describe('/api/me/routing', () => {
  it('GET lists languages, tasks and an empty profile; PATCH saves instantly and needs a saved, non-failed key', async () => {
    const u = await newUser('route')
    const g = await call('get', '/me/routing', u)
    expect(g.status).toBe(200)
    expect(g.body.profile).toEqual({ version: 1, rules: [] })
    expect(g.body.languages.length).toBeGreaterThan(70)
    expect(g.body.languages.filter((l: any) => l.group === 'indic').length).toBe(22)
    expect(g.body.tasks.map((t: any) => t.id)).toEqual(['transcribe', 'transliterate_roman', 'translate'])

    const noKey = await call('patch', '/me/routing', u, { language: 'ta', task: 'transcribe', provider: 'groq' })
    expect(noKey.status).toBe(409)

    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'groq', baseUrl: 'https://api.groq.com/openai/v1', useFor: ['asr', 'llm'], status: 'ok' } as never })
    const ok = await call('patch', '/me/routing', u, { language: 'ta', task: 'transcribe', provider: 'groq' })
    expect(ok.status).toBe(200)
    expect(ok.body.profile.rules).toEqual([{ language: 'ta', task: 'transcribe', chain: [{ type: 'byok', provider: 'groq' }] }])
    const stored = await payload.findByID({ collection: 'users', id: u.id, overrideAccess: true })
    expect((stored as any).routingProfile.rules[0].chain[0].provider).toBe('groq')

    // wrong kind for the task → 400 (groq has no TTS; deepgram can't translate)
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'deepgram', baseUrl: 'https://api.deepgram.com/v1', useFor: ['asr'], status: 'ok' } as never })
    expect((await call('patch', '/me/routing', u, { language: 'ta', task: 'translate', provider: 'deepgram' })).status).toBe(400)

    // failed key is refused
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'openai', baseUrl: 'https://api.openai.com/v1', useFor: ['asr'], status: 'failed' } as never })
    expect((await call('patch', '/me/routing', u, { language: 'hi', task: 'transcribe', provider: 'openai' })).status).toBe(409)

    const back = await call('patch', '/me/routing', u, { language: 'ta', task: 'transcribe', provider: 'builtin' })
    expect(back.body.profile.rules).toEqual([])
  })

  it('PUT replaces the whole profile with validation; signed-out is 401; direct REST writes to the field are ignored', async () => {
    const u = await newUser('route-put')
    const bad = await call('put', '/me/routing', u, { rules: [{ language: 'hi', task: 'transcribe', chain: [{ type: 'byok', provider: 'anthropic' }] }] })
    expect(bad.status).toBe(400)
    const good = await call('put', '/me/routing', u, { version: 1, rules: [{ language: 'world', task: 'translate', chain: [{ type: 'byok', provider: 'gemini' }] }] })
    expect(good.status).toBe(200)
    expect((await call('get', '/me/routing', null)).status).toBe(401)

    // a user PATCHing their own users doc can't smuggle an unvalidated profile in
    await payload.update({ collection: 'users', id: u.id, user: u as never, overrideAccess: false, data: { routingProfile: { rules: [{ language: 'zz', task: 'x' }] } } as never })
    const after = await payload.findByID({ collection: 'users', id: u.id, overrideAccess: true })
    expect((after as any).routingProfile.rules[0].language).toBe('world')
  })
})

describe('transcription follows the per-language choice', () => {
  it('uses the routed provider key for that language and sends the profile to the engine', async () => {
    const { seal } = await import('@/lib/byok/vault')
    const u = await newUser('route-job')
    await (await import('@/lib/minutes')).ensureFreeMinutes(payload, u as never)
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'groq', baseUrl: 'https://api.groq.com/openai/v1', useFor: ['asr'], status: 'ok', sealed: seal('gsk_' + 'a'.repeat(40)) } as never })
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'deepgram', baseUrl: 'https://api.deepgram.com/v1', useFor: ['asr'], status: 'ok', sealed: seal('dg-' + 'b'.repeat(40)) } as never })
    // an LLM-only key (no baseUrl saved → catalogue default) for Roman script, and a failed key
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'openrouter', useFor: ['llm'], status: 'format-ok', sealed: seal('sk-or-' + 'c'.repeat(40)) } as never })
    await payload.create({ collection: 'ai-keys', overrideAccess: true, data: { user: u.id, provider: 'openai', baseUrl: 'https://api.openai.com/v1', useFor: ['asr'], status: 'failed', sealed: seal('sk-' + 'd'.repeat(40)) } as never })
    const { saveRouting, setChoice, EMPTY_PROFILE } = await import('@/lib/routing')
    await saveRouting(payload, u.id, setChoice(setChoice(EMPTY_PROFILE, 'ta', 'transcribe', 'deepgram'), 'ta', 'transliterate_roman', 'openrouter'))
    const proj = await payload.create({ collection: 'projects', overrideAccess: true, data: { title: 'T', owner: u.id, language: 'ta', engineMediaPath: 'u/x.wav' } as never })

    const jobs: any[] = []
    const fakeEngine: any = { createJob: async (j: any) => (jobs.push(j), { id: 'job-1', status: 'queued' }) }
    const { startTranscription } = await import('@/lib/transcribe')
    await startTranscription(payload, proj.id, fakeEngine)
    expect(jobs[0].provider).toMatchObject({ kind: 'deepgram', api_key: 'dg-' + 'b'.repeat(40) })
    expect(jobs[0].routing.rules[0]).toMatchObject({ language: 'ta', task: 'transcribe' })
    // every working key goes along (engine JobRequest.providers) so translit/translate can route elsewhere
    expect(jobs[0].providers.map((p: any) => p.kind).sort()).toEqual(['deepgram', 'groq', 'openrouter'])
    expect(jobs[0].providers.find((p: any) => p.kind === 'groq')).toMatchObject({ api_key: 'gsk_' + 'a'.repeat(40), base_url: 'https://api.groq.com/openai/v1' })
    expect(jobs[0].providers.find((p: any) => p.kind === 'openrouter')).toMatchObject({ base_url: 'https://openrouter.ai/api/v1', api_key: 'sk-or-' + 'c'.repeat(40) })
    expect(jobs[0].providers.some((p: any) => p.kind === 'openai')).toBe(false) // failed key never sent
    const after = await payload.findByID({ collection: 'projects', id: proj.id, overrideAccess: true })
    expect(after.asrProvider).toBe('deepgram')

    // a Hindi project of the same user has no rule → built-in (no provider in the job)
    const hi = await payload.create({ collection: 'projects', overrideAccess: true, data: { title: 'H', owner: u.id, language: 'hi', engineMediaPath: 'u/y.wav' } as never })
    await startTranscription(payload, hi.id, fakeEngine)
    expect(jobs).toHaveLength(2)
    expect(jobs[1].provider).toBeUndefined()
    expect((await payload.findByID({ collection: 'projects', id: hi.id, overrideAccess: true })).asrProvider).toBe('vaakya')
  })
})
