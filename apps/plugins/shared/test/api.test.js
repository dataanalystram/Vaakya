// Unit tests for shared/vaakya-api.js against a mock fetch (no network, no Vaakya server).
const test = require('node:test')
const assert = require('node:assert/strict')
const { createClient, VaakyaApiError } = require('../vaakya-api.js')

const KEY = ['vk', '0123456789ab', 'k'.repeat(32)].join('_') // fake test key, not a secret (gitleaks:allow)

function mockFetch(routes) {
  const calls = []
  const fn = async (url, init = {}) => {
    calls.push({ url, method: init.method || 'GET', headers: init.headers || {}, body: init.body })
    for (const [re, handler] of routes) {
      const m = re.exec(`${init.method || 'GET'} ${url}`)
      if (m) {
        const { status = 200, body = '' } = await handler(m, init)
        return { ok: status >= 200 && status < 300, status, text: async () => (typeof body === 'string' ? body : JSON.stringify(body)) }
      }
    }
    return { ok: false, status: 404, text: async () => '{"error":"not mocked"}' }
  }
  fn.calls = calls
  return fn
}

test('rejects a bad server or key before any request', () => {
  assert.throws(() => createClient({ server: 'http://evil.example', key: KEY, fetchImpl: () => {} }), VaakyaApiError)
  assert.throws(() => createClient({ server: 'vaakya.app', key: 'nope', fetchImpl: () => {} }), /API key/)
})

test('listProjects sends the Bearer key to the Payload REST route and maps docs', async () => {
  const f = mockFetch([[/^GET https:\/\/vaakya\.app\/api\/projects\?depth=0&limit=50&sort=-updatedAt$/, () => ({ body: { docs: [{ id: 7, title: 'Reel', status: 'done', language: 'te', updatedAt: '2026-12-30T10:00:00Z', words: [] }, { id: 8 }] } })]])
  const c = createClient({ server: 'https://vaakya.app', key: KEY, fetchImpl: f })
  const ps = await c.listProjects()
  assert.deepEqual(ps, [
    { id: 7, title: 'Reel', status: 'done', language: 'te', updatedAt: '2026-12-30T10:00:00Z' },
    { id: 8, title: 'Project 8', status: 'draft', language: '', updatedAt: '' },
  ])
  assert.equal(f.calls[0].headers.authorization, `Bearer ${KEY}`)
})

test('exportCaptions posts {format, script} and returns the file text', async () => {
  const f = mockFetch([[/^POST https:\/\/vaakya\.app\/api\/engine\/projects\/7\/export-captions$/, (_m, init) => ({ body: `echo:${init.body}` })]])
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: f })
  assert.equal(await c.exportCaptions(7, 'srt', 'roman'), 'echo:{"format":"srt","script":"roman"}')
  assert.equal(f.calls[0].headers['content-type'], 'application/json')
})

test('API errors surface the server message and the upgrade flag (Free plan read-only key)', async () => {
  const f = mockFetch([[/export-captions/, () => ({ status: 403, body: { error: 'This API key is read-only on the Free plan.', upgrade: true } })]])
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: f })
  await assert.rejects(c.exportCaptions(1), (e) => e instanceof VaakyaApiError && e.status === 403 && e.upgrade === true && /read-only/.test(e.message))
})

test('network failure becomes a readable error', async () => {
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: async () => { throw new Error('ECONNREFUSED') } })
  await assert.rejects(c.summary(), /Could not reach https:\/\/vaakya\.app\/api: ECONNREFUSED/)
})

test('uploadAndCreate: app-server parts (local backend), create project, start transcription', async () => {
  const bytes = new Uint8Array(10).map((_, i) => i)
  const parts = {}
  const f = mockFetch([
    [/^POST .*\/api\/media-uploads$/, (_m, init) => {
      assert.deepEqual(JSON.parse(init.body), { filename: 'seq.wav', size: 10, mime: 'audio/wav' })
      return { status: 201, body: { id: 'u1', partSize: 4, totalParts: 3, received: [], direct: false } }
    }],
    [/^PUT .*\/api\/media-uploads\/u1\/parts\/(\d)$/, (m, init) => {
      parts[m[1]] = Array.from(init.body)
      return { body: { ok: true } }
    }],
    [/^POST .*\/api\/media-uploads\/u1\/complete$/, () => ({ body: { id: 'u1', status: 'ready', error: null } })],
    [/^POST .*\/api\/projects\?depth=0$/, (_m, init) => {
      assert.deepEqual(JSON.parse(init.body), { title: 'My seq', upload: 'u1' })
      return { status: 201, body: { doc: { id: 42 } } }
    }],
    [/^POST .*\/api\/engine\/projects\/42\/transcribe$/, () => ({ body: { jobId: 'j' } })],
  ])
  const progress = []
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: f })
  const r = await c.uploadAndCreate({ bytes, filename: 'seq.wav', mime: 'audio/wav', title: 'My seq', startTranscription: true, onProgress: (p) => progress.push(p) })
  assert.deepEqual(r, { projectId: 42, uploadId: 'u1', transcription: { started: true } })
  assert.deepEqual(parts, { 1: [0, 1, 2, 3], 2: [4, 5, 6, 7], 3: [8, 9] })
  assert.deepEqual(progress, [1 / 3, 2 / 3, 1])
})

test('uploadAndCreate: direct (R2) parts go to presigned URLs without the API key', async () => {
  const bytes = new Uint8Array(6)
  const f = mockFetch([
    [/^POST .*\/api\/media-uploads$/, () => ({ status: 201, body: { id: 9, partSize: 5, totalParts: 2, direct: true } })],
    [/^GET .*\/api\/media-uploads\/9\/part-urls\?parts=1,2$/, () => ({ body: { urls: [{ n: 1, url: 'https://r2.example/p1' }, { n: 2, url: 'https://r2.example/p2' }] } })],
    [/^PUT https:\/\/r2\.example\/p\d$/, () => ({ body: '' })],
    [/complete$/, () => ({ body: {} })],
    [/^POST .*\/api\/projects\?depth=0$/, () => ({ status: 201, body: { doc: { id: 5 } } })],
  ])
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: f })
  const r = await c.uploadAndCreate({ bytes, filename: 'a.wav', mime: 'audio/wav', title: '' })
  assert.equal(r.projectId, 5)
  assert.equal(r.transcription, null)
  const r2 = f.calls.filter((x) => x.url.startsWith('https://r2.example'))
  assert.equal(r2.length, 2)
  for (const x of r2) assert.equal(x.headers.authorization, undefined)
  assert.equal(r2[1].body.byteLength, 1)
})

test('uploadAndCreate: a transcription refusal is reported, the project still exists', async () => {
  const f = mockFetch([
    [/media-uploads$/, () => ({ status: 201, body: { id: 'u', partSize: 8, totalParts: 1 } })],
    [/parts\/1$/, () => ({ body: {} })],
    [/complete$/, () => ({ body: {} })],
    [/projects\?depth=0$/, () => ({ status: 201, body: { doc: { id: 1 } } })],
    [/transcribe$/, () => ({ status: 402, body: { error: 'Not enough minutes.', upgrade: true } })],
  ])
  const c = createClient({ server: 'vaakya.app', key: KEY, fetchImpl: f })
  const r = await c.uploadAndCreate({ bytes: new Uint8Array(3), filename: 'a.wav', mime: 'audio/wav', title: 't', startTranscription: true })
  assert.deepEqual(r.transcription, { started: false, error: 'Not enough minutes.', upgrade: true })
})
