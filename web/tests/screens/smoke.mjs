/**
 * Functional smoke of the app screens' endpoints against a running dev app + engine (VAAKYA_ASR=fake).
 * Every step calls the same endpoint the UI button calls. Prints PASS/FAIL per step; exit 1 on failure.
 *   BASE=http://localhost:3000 MEDIA=<small mp4 with audio> node tests/screens/smoke.mjs
 */
import { request } from '@playwright/test'
import fs from 'node:fs'

const BASE = process.env.BASE || 'http://localhost:3000'
const MEDIA = process.env.MEDIA
const ctx = await request.newContext({ baseURL: BASE, timeout: 240_000 })
let fails = 0
const results = []
async function step(name, fn) {
  try {
    const r = await fn()
    results.push({ name, ok: true, info: r ?? '' })
    console.log(`PASS ${name}${r ? ` — ${typeof r === 'string' ? r : JSON.stringify(r).slice(0, 160)}` : ''}`)
    return r
  } catch (e) {
    fails++
    results.push({ name, ok: false, info: String(e.message || e) })
    console.log(`FAIL ${name} — ${String(e.message || e).slice(0, 300)}`)
  }
}
const j = async (res, want = 200) => {
  const body = await res.json().catch(() => ({}))
  if (res.status() !== want) throw new Error(`HTTP ${res.status()} ${JSON.stringify(body).slice(0, 200)}`)
  return body
}

const email = `smoke-${Date.now()}@example.test`
const dev = crypto.randomUUID()
await step('sign-up', async () => j(await ctx.post('/api/auth/sign-up', { data: { email, password: 'Correct-Horse-Battery-9!', name: 'Smoke', turnstileToken: process.env.TURNSTILE_TOKEN || '', deviceId: dev } })))
await step('verify email (dev outbox)', async () => {
  const o = await j(await ctx.get(`/api/dev/outbox?to=${encodeURIComponent(email)}`))
  const m = o.messages.map((x) => x.text || x.html || '').join('\n')
  const token = /token=([A-Za-z0-9_-]+)/.exec(m)?.[1]
  if (!token) throw new Error('no token in outbox')
  await j(await ctx.post('/api/auth/verify-email', { data: { token, deviceId: dev } }))
  const s = await j(await ctx.get('/api/me/summary'))
  if (!(s.minutes.seconds > 0)) throw new Error('no free minutes after verify')
  return `${s.minutes.seconds / 60} min`
})
await step('routing GET', async () => {
  const r = await j(await ctx.get('/api/me/routing'))
  return `${r.languages.length} languages, ${r.profile.rules.length} rules`
})
await step('routing PATCH without key → 409', async () => j(await ctx.patch('/api/me/routing', { data: { language: 'hi', task: 'transcribe', provider: 'groq' } }), 409))
await step('routing PATCH builtin', async () => j(await ctx.patch('/api/me/routing', { data: { language: 'hi', task: 'transcribe', provider: 'builtin' } })))

const proj = await step('create project (/new)', async () => (await j(await ctx.post('/api/projects', { data: { title: 'Smoke', language: 'hi', script: 'native', aspect: '9:16', status: 'draft' } }), 201)).doc)
const pid = proj?.id

async function upload(path, mime) {
  const buf = fs.readFileSync(path)
  const u = await j(await ctx.post('/api/media-uploads', { data: { filename: path.split('/').pop(), size: buf.length, mime } }), 201)
  // parts out of order to prove any-order assembly; resume check after the first part
  const order = Array.from({ length: u.totalParts }, (_, i) => i + 1).reverse()
  for (const [k, n] of order.entries()) {
    const chunk = buf.subarray((n - 1) * u.partSize, Math.min(buf.length, n * u.partSize))
    await j(await ctx.put(`/api/media-uploads/${u.id}/parts/${n}`, { data: chunk, headers: { 'content-type': 'application/octet-stream' } }))
    if (k === 0) {
      const st = await j(await ctx.get(`/api/media-uploads/${u.id}`))
      if (!st.received.includes(n)) throw new Error('resume status missing part')
    }
  }
  return j(await ctx.post(`/api/media-uploads/${u.id}/complete`))
}

if (MEDIA && pid) {
  const v = await step('resumable upload video (parts + complete + engine probe)', async () => {
    const r = await upload(MEDIA, 'video/mp4')
    return { id: r.id, enginePath: r.enginePath, duration: r.probe?.duration }
  })
  if (v) await step('attach upload + audioUpload', async () => j(await ctx.patch(`/api/projects/${pid}`, { data: { upload: v.id, audioUpload: v.id } })))
  await step('player source (Range 206)', async () => {
    const r = await ctx.get(`/api/engine/projects/${pid}/source`, { headers: { range: 'bytes=0-99' } })
    if (r.status() !== 206) throw new Error(`HTTP ${r.status()}`)
    return `${r.headers()['content-range']}`
  })
  await step('Generate captions (transcribe)', async () => j(await ctx.post(`/api/engine/projects/${pid}/transcribe`), 202))
  await step('poll sync until done', async () => {
    for (let i = 0; i < 60; i++) {
      const s = await j(await ctx.post(`/api/engine/projects/${pid}/sync`))
      if (s.status === 'done') return 'done'
      if (s.status === 'failed' || s.status === 'draft') throw new Error(s.error || s.status)
      await new Promise((r) => setTimeout(r, 2000))
    }
    throw new Error('timeout')
  })
}
const p2 = pid ? await j(await ctx.get(`/api/projects/${pid}?depth=0`)) : null
if (p2 && !(p2.words ?? []).length) {
  await step('seed words via PATCH (no media given)', async () => j(await ctx.patch(`/api/projects/${pid}`, { data: { words: [{ text: 'नमस्ते', start: 0.2, end: 0.6 }, { text: 'उम्म', start: 0.7, end: 1.0 }, { text: 'दोस्तों', start: 3.2, end: 3.7 }, { text: 'दोस्तों', start: 3.8, end: 4.2 }], durationSec: 5 } })))
}
await step('edit a word (PATCH words)', async () => {
  const p = await j(await ctx.get(`/api/projects/${pid}?depth=0`))
  const w = p.words ?? p.transcript?.words
  w[0] = { ...w[0], text: w[0].text + '!' }
  await j(await ctx.patch(`/api/projects/${pid}`, { data: { words: w } }))
  return `${w.length} words`
})
await step('Roman view (romanize)', async () => (await j(await ctx.post('/api/engine/romanize', { data: { text: 'नमस्ते दोस्तों', lang: 'hi' } }))).text)
await step('style gallery + search', async () => {
  const r = await j(await ctx.get('/api/engine/styles?q=neon'))
  const t = await ctx.get(`/api/engine/styles/${r.styles[0].id}/thumb`)
  if (t.headers()['content-type'] !== 'image/png') throw new Error('thumb not png')
  return `${r.styles.length} match "neon"`
})
await step('font search', async () => `${(await j(await ctx.get('/api/engine/fonts?q=noto&script=Devanagari'))).fonts.length} fonts`)
await step('pick style + font (PATCH)', async () => j(await ctx.patch(`/api/projects/${pid}`, { data: { stylePreset: 'chai-break', font: 'Anton', styleOverrides: { font: { family: 'Anton' } } } })))
await step('Exact preview (PNG)', async () => {
  const p = await j(await ctx.get(`/api/projects/${pid}?depth=0`))
  const r = await ctx.post('/api/engine/preview', { data: { preset: 'chai-break', overrides: { font: { family: 'Anton' } }, words: p.words, t: (p.words[0].start ?? 0) + 0.1, width: 360, height: 640 } })
  if (r.status() !== 200 || r.headers()['content-type'] !== 'image/png') throw new Error(`HTTP ${r.status()} ${await r.text()}`)
  return `${(await r.body()).length} bytes`
})
const plan = await step('Auto Trim: find cuts', async () => {
  const r = await j(await ctx.post(`/api/engine/projects/${pid}/trim-plan`))
  return { cuts: r.trimPlan.cuts.length, reasons: [...new Set(r.trimPlan.cuts.map((c) => c.reason))] }
})
if (plan?.cuts) {
  await step('Auto Trim: restore then re-apply a cut (twice → plan stays valid)', async () => {
    const p = await j(await ctx.get(`/api/projects/${pid}?depth=0`))
    const c = p.trimPlan.cuts[0]
    const a = await j(await ctx.post(`/api/engine/projects/${pid}/trim-toggle`, { data: { cutId: c.id, active: !c.active } }))
    const b = await j(await ctx.post(`/api/engine/projects/${pid}/trim-toggle`, { data: { cutId: c.id, active: c.active } }))
    if (a.trimPlan.cuts[0].active === b.trimPlan.cuts[0].active) throw new Error('toggle did not flip')
    return `cut ${c.id}: ${c.reason}`
  })
}
await step('timeline save (music lane + text)', async () => {
  const lib = await j(await ctx.get('/api/library/music'))
  const tl = { aspect: '9:16', background: '#14161a', tracks: [{ kind: 'video', clips: [] }, { kind: 'audio', clips: [] }, { kind: 'music', clips: [{ id: 'm1', src: lib.tracks[0].enginePath, in: 0, out: 5, start: 0, volume: 0.3, fade_in: 1 }] }, { kind: 'text', clips: [{ id: 't1', start: 0, end: 2, text: { text: 'Hi', size: 0.07 } }] }, { kind: 'caption', caption: {} }], ducking: { enabled: true } }
  await j(await ctx.patch(`/api/projects/${pid}`, { data: { timeline: tl } }))
  return `${lib.tracks.length} library tracks`
})
await step('subtitles export SRT', async () => {
  const r = await ctx.post(`/api/engine/projects/${pid}/export-captions`, { data: { format: 'srt', script: 'native' } })
  const t = await r.text()
  if (r.status() !== 200 || !t.includes('-->')) throw new Error(`HTTP ${r.status()} ${t.slice(0, 120)}`)
  return t.split('\n').slice(0, 3).join(' | ')
})
await step('subtitles export ASS on Free → 402 (plan gate)', async () => j(await ctx.post(`/api/engine/projects/${pid}/export-captions`, { data: { format: 'ass' } }), 402))
await step('cloud render on Free → 402 (no cloud export minutes)', async () => (await j(await ctx.post(`/api/engine/projects/${pid}/render`, { data: { export: { container: 'mp4', codec: 'h264', resolution: 1080, fps: 30, quality: 'standard' } } }), 402)).error)
fs.writeFileSync(process.env.OUT || 'smoke-result.json', JSON.stringify({ at: new Date().toISOString(), fails, results }, null, 2))
console.log(`\n${results.length - fails}/${results.length} passed`)
process.exit(fails ? 1 : 0)
