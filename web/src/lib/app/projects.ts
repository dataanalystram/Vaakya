/**
 * Editor/engine endpoints: every editor button ends up here and then in the Rust engine.
 *   styles / fonts / preview  → engine catalogue + rasterizer
 *   transcribe / sync        → engine ASR job (minutes debited once)
 *   romanize / trim toggle   → engine stateless helpers
 *   export-captions          → SRT/VTT/ASS/TXT/JSON (plan-gated)
 *   render                   → multi-track timeline render (plan-gated resolution/fps/format)
 */
import type { PayloadRequest } from 'payload'
import { EngineClient, type EngineWord } from '../engine'
import { CLOUD_EXPORT_MAX, limitsFor } from '../storage'
import { PREMIUM_MULTIPLIER, premiumAvailable, PremiumUnavailable } from '../premium'
import { debitExport, poolLeft } from '../minutes'
import { checkDeviceTranscript, InsufficientMinutes, startTranscription, syncProject } from '../transcribe'
import { readBody, reply } from '../auth/endpoints'
import { wrap } from './http'
import { presign, r2Config } from '../s3'
import { Readable } from 'node:stream'
import { applyTrimToTimeline, planOf } from './trim'
import { byokProviderFor, routingOf } from '../routing'
import { userProviders } from '../byok/route'

const ReadableStreamFrom = (s: NodeJS.ReadableStream) => Readable.toWeb(s as Readable) as unknown as ReadableStream

const engine = () => new EngineClient()

type Proj = Record<string, any> & { id: string | number }

export { HttpError, userOf, wrap } from './http'
import { HttpError, userOf } from './http'

export async function ownedProject(req: PayloadRequest, id?: string): Promise<Proj> {
  const u = userOf(req)
  const pid = id ?? (req.routeParams?.id as string)
  try {
    return (await req.payload.findByID({ collection: 'projects', id: pid, user: u as never, overrideAccess: false, depth: 1 })) as Proj
  } catch {
    throw new HttpError(404, 'Project not found.')
  }
}

const q = (req: PayloadRequest) => new URL(req.url || 'http://x/').searchParams

/** Words currently used for captions: edited words if any, else the transcript. */
export function projectWords(p: Proj): EngineWord[] {
  const w = (p.words as EngineWord[] | null) ?? (p.transcript?.words as EngineWord[] | undefined) ?? []
  return w.filter((x) => x && typeof x.text === 'string' && Number.isFinite(x.start) && Number.isFinite(x.end))
}

export function enginePathOf(p: Proj): string | null {
  if (p.upload && typeof p.upload === 'object' && p.upload.enginePath) return p.upload.enginePath as string
  return (p.engineMediaPath as string) || null
}

/** Default timeline when the user has not touched the multi-track editor. */
export function defaultTimeline(p: Proj) {
  const src = enginePathOf(p)
  const words = projectWords(p)
  return {
    aspect: p.aspect || '9:16',
    background: p.background || '#14161a',
    tracks: [
      { kind: 'video', clips: src ? [{ id: 'main', src, in: 0 }] : [] },
      { kind: 'music', clips: [] },
      { kind: 'text', clips: [] },
      { kind: 'caption', caption: { words, preset: p.stylePreset || 'plain-speak', overrides: p.styleOverrides ?? null } },
    ],
  }
}

/** Keep caption words/style in sync and engine paths safe inside a client-supplied timeline. */
function sanitizeTimeline(p: Proj, tl: any) {
  const t = structuredClone(tl ?? defaultTimeline(p))
  if (!Array.isArray(t.tracks)) throw new HttpError(400, 'Timeline has no tracks.')
  for (const tr of t.tracks) {
    if (!['video', 'audio', 'music', 'text', 'caption'].includes(tr.kind)) throw new HttpError(400, `Unknown lane ${tr.kind}`)
    for (const c of tr.clips ?? []) {
      if (c.src != null && (typeof c.src !== 'string' || c.src.includes('..'))) throw new HttpError(400, 'Bad clip source.')
    }
    if (tr.kind === 'caption') tr.caption = { ...(tr.caption ?? {}), words: projectWords(p), preset: p.stylePreset || tr.caption?.preset || 'plain-speak', overrides: p.styleOverrides ?? tr.caption?.overrides ?? null, behind_subject: tr.caption?.behind_subject === true }
  }
  return t
}

const QUALITY = ['draft', 'standard', 'high', 'max'] as const
const FORMAT_KEY: Record<string, string> = { 'mp4:h264': 'mp4_h264', 'mp4:h265': 'mp4_hevc', 'mov:h264': 'mov_h264', 'mov:prores': 'mov_prores', 'webm:vp9': 'webm_vp9', m4a: 'm4a_aac', mp3: 'mp3', wav: 'wav' }

export async function checkExportAllowed(req: PayloadRequest, userId: string | number, ex: Record<string, any>) {
  const { limits, slug } = await limitsFor(req.payload, userId)
  const container = String(ex.container ?? 'mp4')
  const codec = String(ex.codec ?? 'h264')
  const key = ['m4a', 'mp3', 'wav'].includes(container) ? FORMAT_KEY[container] : FORMAT_KEY[`${container}:${codec}`]
  if (!key) throw new HttpError(400, 'Unsupported export format.')
  const allowed = limits.exportFormats
  const ok = !allowed || allowed.includes(key) || (key === 'mov_prores' && allowed.some((f) => f.startsWith('mov_prores')))
  if (!ok) throw new HttpError(402, `Your ${slug} plan doesn't include this format. Upgrade to unlock it.`, { upgrade: true })
  const quality = QUALITY.includes(ex.quality) ? ex.quality : 'standard'
  if (limits.bitratePresets && !(limits.bitratePresets.includes(quality) || (ex.bitrate_kbps && limits.bitratePresets.includes('custom'))))
    throw new HttpError(402, `“${quality}” quality isn't in your plan.`, { upgrade: true })
  if (ex.bitrate_kbps && limits.bitratePresets && !limits.bitratePresets.includes('custom')) throw new HttpError(402, 'Custom bitrate needs Pro or Studio.', { upgrade: true })
  return { limits, quality }
}

export const projectEndpoints = [
  wrap('get', '/engine/premium', async (req) => {
    userOf(req)
    return reply(200, { available: premiumAvailable(), multiplier: PREMIUM_MULTIPLIER, provider: 'ElevenLabs Scribe' })
  }),
  wrap('get', '/engine/styles', async (req) => {
    userOf(req)
    return reply(200, await engine().styles(q(req).get('q') ?? ''))
  }),
  wrap('get', '/engine/styles/:id/thumb', async (req) => {
    const r = await engine().styleThumb(String(req.routeParams?.id))
    return new Response(await r.arrayBuffer(), { headers: { 'content-type': 'image/png', 'cache-control': 'public, max-age=86400' } })
  }),
  // Brand fonts: count limited by plan (plan_limits custom_fonts); kept in the user's preferences as {id, family}
  wrap('get', '/engine/fonts/mine', async (req) => {
    const u = userOf(req)
    const cur = await req.payload.findByID({ collection: 'users', id: u.id, depth: 0, overrideAccess: true })
    const { limits } = await limitsFor(req.payload, u.id)
    return reply(200, { fonts: ((cur.preferences as any)?.customFonts ?? []) as unknown[], max: limits.customFonts })
  }),
  wrap('post', '/engine/fonts/upload', async (req) => {
    const u = userOf(req)
    const { limits } = await limitsFor(req.payload, u.id)
    const cur = await req.payload.findByID({ collection: 'users', id: u.id, depth: 0, overrideAccess: true })
    const prefs = { ...((cur.preferences as object) ?? {}) } as Record<string, any>
    const mine: { id: string; family: string }[] = Array.isArray(prefs.customFonts) ? prefs.customFonts : []
    const buf = new Uint8Array(await (req as unknown as Request).arrayBuffer())
    if (buf.byteLength < 1000 || buf.byteLength > 15 * 1024 * 1024) throw new HttpError(400, 'Upload a .ttf or .otf font between 1 KB and 15 MB.')
    const sig = String.fromCharCode(...buf.slice(0, 4))
    if (!(sig === 'OTTO' || sig === 'true' || (buf[0] === 0 && buf[1] === 1 && buf[2] === 0 && buf[3] === 0))) throw new HttpError(400, 'That file is not a TrueType or OpenType font.')
    let r: { id: string; family: string }
    try {
      r = await engine().uploadFont(buf)
    } catch (e) {
      throw new HttpError(400, `That font could not be read: ${(e as Error).message}`)
    }
    if (!mine.some((f) => f.id === r.id)) {
      if (mine.length >= limits.customFonts) throw new HttpError(402, limits.customFonts ? `Your plan holds ${limits.customFonts} custom font${limits.customFonts > 1 ? 's' : ''}. Remove one or upgrade.` : 'Custom fonts need a paid plan.', { upgrade: true })
      mine.push({ id: r.id, family: String(r.family).slice(0, 80) })
    }
    prefs.customFonts = mine
    await req.payload.update({ collection: 'users', id: u.id, overrideAccess: true, data: { preferences: prefs } as never })
    return reply(200, { font: r, fonts: mine, max: limits.customFonts })
  }),
  wrap('delete', '/engine/fonts/mine/:fid', async (req) => {
    const u = userOf(req)
    const fid = String((req as any).routeParams?.fid ?? '')
    const cur = await req.payload.findByID({ collection: 'users', id: u.id, depth: 0, overrideAccess: true })
    const prefs = { ...((cur.preferences as object) ?? {}) } as Record<string, any>
    prefs.customFonts = (Array.isArray(prefs.customFonts) ? prefs.customFonts : []).filter((f: { id: string }) => f.id !== fid)
    await req.payload.update({ collection: 'users', id: u.id, overrideAccess: true, data: { preferences: prefs } as never })
    return reply(200, { fonts: prefs.customFonts })
  }),
  wrap('get', '/engine/fonts', async (req) => {
    userOf(req)
    return reply(200, await engine().fonts(q(req).get('q') ?? '', q(req).get('script') ?? ''))
  }),
  wrap('post', '/engine/preview', async (req) => {
    userOf(req)
    const b = await readBody(req)
    const r = await engine().preview({ preset: b.preset, overrides: b.overrides ?? null, words: b.words ?? [], t: Number(b.t ?? 0.6), width: Math.min(720, Number(b.width ?? 360)), height: Math.min(1280, Number(b.height ?? 640)) })
    return new Response(await r.arrayBuffer(), { headers: { 'content-type': 'image/png', 'cache-control': 'no-store' } })
  }),
  wrap('post', '/engine/romanize', async (req) => {
    userOf(req)
    const b = await readBody(req)
    return reply(200, await engine().romanize(String(b.text ?? '').slice(0, 20000), String(b.lang ?? 'hi')))
  }),

  wrap('post', '/engine/projects/:id/transcribe', async (req) => {
    const p = await ownedProject(req)
    const b = await readBody(req).catch(() => ({}) as Record<string, unknown>)
    let device
    if (b && (b as Record<string, unknown>).device_transcript) {
      try {
        device = checkDeviceTranscript((b as Record<string, unknown>).device_transcript)
      } catch (e) {
        throw new HttpError(400, (e as Error).message)
      }
    }
    try {
      const quality = (b as Record<string, unknown>)?.quality === 'best' ? 'best' : 'standard'
      const jobId = await startTranscription(req.payload, p.id, undefined, device, quality)
      return reply(202, { jobId })
    } catch (e) {
      if (e instanceof PremiumUnavailable) return reply(503, { error: e.message, code: 'premium-off' })
      if (e instanceof InsufficientMinutes) return reply(402, { error: "You're out of minutes. Top up or upgrade to keep going.", upgrade: true })
      const m = String((e as Error)?.message ?? '')
      if (m === 'project has no media') throw new HttpError(409, 'Upload a video or audio file first.')
      if (/No working transcription key/.test(m)) throw new HttpError(409, m)
      throw e
    }
  }),
  wrap('post', '/engine/projects/:id/sync', async (req) => {
    const p = await ownedProject(req)
    const s = await syncProject(req.payload, p.id)
    return reply(200, { status: s.status, error: s.error ?? null })
  }),

  /** Auto Trim: restore / re-apply one cut (non-destructive). */
  wrap('post', '/engine/projects/:id/trim-toggle', async (req) => {
    const p = await ownedProject(req)
    const b = await readBody(req)
    if (!p.trimPlan) throw new HttpError(409, 'Run Auto Trim first.')
    const r = (await engine().trimToggle({ plan: p.trimPlan, id: Number(b.cutId), active: Boolean(b.active) })) as { plan: unknown; output_duration?: number }
    await req.payload.update({ collection: 'projects', id: p.id, overrideAccess: true, data: { trimPlan: r.plan as never } })
    return reply(200, { trimPlan: r.plan, outputDuration: r.output_duration ?? null })
  }),

  /** Auto Trim from the existing transcript: plan cuts (silence / filler / stutter / repeated take). */
  wrap('post', '/engine/projects/:id/trim-plan', async (req) => {
    const p = await ownedProject(req)
    const words = projectWords(p)
    if (!words.length) throw new HttpError(409, 'Generate captions first — Auto Trim reads the words.')
    const duration = Number(p.durationSec || p.transcript?.duration || words[words.length - 1].end)
    // same audio as the caption job that was already charged → no second debit (one shared pool, R1)
    const plan = await engine().trimPlan({ words, duration, lang: p.language || null })
    await req.payload.update({ collection: 'projects', id: p.id, overrideAccess: true, data: { trimPlan: plan as never, autoTrim: true } })
    return reply(200, { trimPlan: plan })
  }),

  wrap('post', '/engine/projects/:id/export-captions', async (req) => {
    const p = await ownedProject(req)
    const b = await readBody(req)
    const format = String(b.format ?? 'srt').toLowerCase()
    const key = format === 'json' ? 'json_words' : format
    const { limits } = await limitsFor(req.payload, userOf(req).id)
    if (limits.exportFormats && !limits.exportFormats.includes(key)) throw new HttpError(402, `${format.toUpperCase()} export isn't in your plan.`, { upgrade: true })
    const script = String(b.script ?? 'native')
    let words = projectWords(p)
    if (!words.length) throw new HttpError(409, 'No captions yet. Generate captions first.')
    let romanBy = ''
    if (script === 'roman' && p.language) {
      // Language & AI: an own-key rule for Roman script in this language routes through the engine's
      // /v1/text with every saved key; otherwise (or if that fails) the built-in transliterator.
      const ownerId = userOf(req).id
      const routing = await routingOf(req.payload, ownerId)
      if (byokProviderFor(routing, p.language, 'transliterate_roman')) {
        try {
          const r = await engine().text({ task: 'transliterate_roman', lines: words.map((w) => w.text), source_lang: p.language, routing, providers: await userProviders({ payload: req.payload }, ownerId) })
          if (r.lines?.length === words.length) {
            words = words.map((w, i) => ({ ...w, text: r.lines[i] }))
            romanBy = r.by
          }
        } catch {
          romanBy = ''
        }
      }
      if (!romanBy) {
        const r = await engine().romanize(words.map((w) => w.text).join('\n'), p.language)
        const parts = r.text.split('\n')
        if (parts.length === words.length) words = words.map((w, i) => ({ ...w, text: parts[i] }))
        romanBy = 'builtin'
      }
    }
    const res = await engine().exportCaptions({ words, format, preset: p.stylePreset ?? undefined })
    const j = (await res.json()) as { content: string; format: string }
    const name = `${String(p.title || 'captions').replace(/[^\p{L}\p{N}_-]+/gu, '-')}.${j.format}`
    return new Response(j.content, { headers: { 'content-type': 'text/plain; charset=utf-8', 'content-disposition': `attachment; filename="${encodeURIComponent(name)}"`, ...(romanBy ? { 'x-vaakya-roman-by': romanBy } : {}) } })
  }),

  wrap('post', '/engine/projects/:id/render', async (req) => {
    const p = await ownedProject(req)
    const u = userOf(req)
    const b = await readBody(req)
    const ex = (b.export ?? {}) as Record<string, any>
    const { limits, quality } = await checkExportAllowed(req, u.id, ex)
    const pool = await poolLeft(req.payload, u.id, 'cloud-export')
    if (pool.seconds <= 0)
      throw new HttpError(402, 'No cloud export minutes left on your plan. Export on your device with the Vaakya desktop app, or upgrade.', { upgrade: true, code: 'cloud-export-empty' })
    const timeline = sanitizeTimeline(p, (b.timeline ?? p.timeline) as never)
    // Auto Trim: active cuts of the project's trimPlan are applied to the rendered copy only (the saved
    // timeline stays in source time so toggling cuts later still works). `applyTrim: false` skips it.
    // "Captions behind me" (editor export): the engine renders the timeline, then burns captions with the person in front
    if (typeof b.behindSubject === 'boolean') for (const tr of timeline.tracks as any[]) if (tr.kind === 'caption' && tr.caption) tr.caption.behind_subject = b.behindSubject
    const trimmed = b.applyTrim === false ? { timeline, applied: false, outputDuration: null } : applyTrimToTimeline(timeline, planOf(p.trimPlan), enginePathOf(p))
    const hasMedia = timeline.tracks.some((t: any) => (t.clips ?? []).some((c: any) => c.src))
    if (!hasMedia && !projectWords(p).length) throw new HttpError(409, 'Add a video or captions before exporting.')
    const plan = (await req.payload.findByID({ collection: 'users', id: u.id, depth: 1, overrideAccess: true })).plan as { watermark?: boolean } | null
    const r = await engine().createTimelineRender({
      account: String(u.id),
      timeline: trimmed.timeline,
      export: {
        container: ex.container ?? 'mp4',
        codec: ex.codec ?? 'h264',
        resolution: Number(ex.resolution ?? 1080),
        fps: Number(ex.fps ?? 30),
        quality,
        bitrate_kbps: ex.bitrate_kbps ? Number(ex.bitrate_kbps) : null,
      },
      // cloud export is capped at 1080p30 for every plan; 4K / 60 fps render on the user's device
      entitlements: { max_height: Math.min(limits.maxHeight, CLOUD_EXPORT_MAX.height), max_fps: Math.min(limits.maxFps, CLOUD_EXPORT_MAX.fps), watermark: Boolean(plan?.watermark) },
      idempotency_key: b.idempotencyKey ? `render:${p.id}:${String(b.idempotencyKey).slice(0, 80)}` : undefined,
    })
    const renders = [{ id: r.id, status: r.status, export: ex, trimmed: trimmed.applied, createdAt: new Date().toISOString() }, ...((p.renders as unknown[]) ?? [])].slice(0, 20)
    await req.payload.update({ collection: 'projects', id: p.id, overrideAccess: true, data: { renders: renders as never, timeline: timeline as never } })
    return reply(202, { id: r.id, status: r.status, trimmed: trimmed.applied, outputDuration: trimmed.outputDuration })
  }),

  wrap('get', '/engine/projects/:id/renders/:rid', async (req) => {
    const p = await ownedProject(req)
    const rid = String(req.routeParams?.rid)
    if (!((p.renders as { id: string }[]) ?? []).some((r) => r.id === rid)) throw new HttpError(404, 'Export not found.')
    const r = (await engine().getRender(rid)) as Record<string, any>
    if (r.status === 'done') {
      const secs = Number(r.timeline_report?.duration ?? r.report?.duration ?? 0)
      if (secs > 0) await debitExport(req.payload, userOf(req).id, rid, secs)
    }
    return reply(200, { id: r.id, status: r.status, error: r.error ?? null, report: r.timeline_report ?? r.report ?? null })
  }),

  wrap('get', '/engine/projects/:id/renders/:rid/file', async (req) => {
    const p = await ownedProject(req)
    const rid = String(req.routeParams?.rid)
    if (!((p.renders as { id: string }[]) ?? []).some((r) => r.id === rid)) throw new HttpError(404, 'Export not found.')
    const r = await engine().renderFile(rid)
    const h = new Headers()
    for (const k of ['content-type', 'content-disposition', 'content-length']) {
      const v = r.headers.get(k)
      if (v) h.set(k, v)
    }
    return new Response(r.body, { headers: h })
  }),

  /** Media for the editor's player: local uploads stream with Range support; R2 uploads redirect to a presigned GET. */
  wrap('get', '/engine/projects/:id/source', async (req) => {
    const p = await ownedProject(req)
    const media = p.media as { url?: string } | null
    if (media?.url) return Response.redirect(new URL(media.url, process.env.APP_URL || 'http://localhost:3000'), 302)
    const up = (p.upload && typeof p.upload === 'object' ? p.upload : null) as Record<string, any> | null
    const which = q(req).get('track') === 'audio' && p.audioUpload && typeof p.audioUpload === 'object' ? (p.audioUpload as Record<string, any>) : up
    if (!which || which.status !== 'complete' || !which.enginePath) throw new HttpError(404, 'No playable source yet.')
    if (which.backend === 'r2') {
      const cfg = r2Config()
      if (!cfg) throw new HttpError(503, 'Storage is not configured.')
      return Response.redirect(presign(cfg, 'GET', which.objectKey, {}, 3600), 302)
    }
    const fs = await import('node:fs')
    const path = await import('node:path')
    const root = path.resolve(process.env.ENGINE_MEDIA_ROOT || process.env.VAAKYA_MEDIA_ROOT || 'engine-media')
    const file = path.resolve(root, which.enginePath)
    if (!file.startsWith(root + path.sep)) throw new HttpError(400, 'Bad path.')
    const st = await fs.promises.stat(file).catch(() => null)
    if (!st) throw new HttpError(404, 'The file has expired from storage.')
    const type = String(which.mime || 'video/mp4')
    const m = /bytes=(\d*)-(\d*)/.exec(req.headers.get('range') ?? '')
    if (m) {
      const start = m[1] ? Number(m[1]) : Math.max(0, st.size - Number(m[2]))
      const end = m[1] && m[2] ? Math.min(Number(m[2]), st.size - 1) : st.size - 1
      if (start >= st.size || start > end) return new Response(null, { status: 416, headers: { 'content-range': `bytes */${st.size}` } })
      const stream = fs.createReadStream(file, { start, end })
      return new Response(ReadableStreamFrom(stream), { status: 206, headers: { 'content-type': type, 'accept-ranges': 'bytes', 'content-length': String(end - start + 1), 'content-range': `bytes ${start}-${end}/${st.size}`, 'cache-control': 'private, max-age=600' } })
    }
    return new Response(ReadableStreamFrom(fs.createReadStream(file)), { headers: { 'content-type': type, 'accept-ranges': 'bytes', 'content-length': String(st.size), 'cache-control': 'private, max-age=600' } })
  }),
]
