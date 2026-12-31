/**
 * HTTP client for the Rust engine (vaakya-server). All media processing happens there; this app only
 * orchestrates and keeps accounts and minutes.
 *
 * Every request is HMAC-signed (engine/crates/vaakya-server/src/sign.rs):
 *   x-vaakya-ts: unix seconds
 *   x-vaakya-sig: hex(HMAC_SHA256(token, "v1\n{ts}\n{METHOD}\n{path?query}\n{hex(SHA256(body))}"))
 * so the engine can run on a separate container/VM (e.g. Cloudflare Containers) and refuse plain
 * bearer tokens (VAAKYA_REQUIRE_SIGNED=1).
 */
import crypto from 'node:crypto'

export type Meter = 'caption_seconds' | 'trim_seconds' | 'translit_seconds'

export interface EngineUsage {
  job_id: string
  account: string
  meter: Meter
  seconds: number
  billed_seconds: number
}

export interface EngineWord {
  text: string
  start: number
  end: number
}

export interface EngineJob {
  id: string
  status: 'queued' | 'running' | 'done' | 'failed'
  error?: string | null
  error_code?: string | null
  attempts: number
  result?: {
    transcript: { language: string; words: EngineWord[]; duration: number }
    cues: unknown[]
    cues_roman?: unknown[] | null
    srt: string
    srt_roman?: string | null
    trim?: unknown
    usage: EngineUsage[]
    warnings: string[]
    timings: Record<string, unknown>
  } | null
}

export interface JobRequest {
  account: string
  media_path: string
  language?: string | null
  script?: 'native' | 'roman' | 'both'
  trim?: Record<string, unknown> | null
  quota?: { caption_seconds?: number; trim_seconds?: number; translit_seconds?: number }
  idempotency_key?: string
  routing?: unknown
  provider?: { kind: string; name?: string; base_url: string; api_key: string; model: string | null }
  providers?: { kind: string; name?: string; base_url: string; api_key: string; model: string | null }[]
}

export interface RenderRequest {
  account: string
  media_path?: string | null
  words: EngineWord[]
  preset?: string
  overrides?: Record<string, unknown> | null
  aspect?: string
  resolution?: number
  fps?: number
  output?: { kind: 'mp4' } | { kind: 'alpha-webm' } | { kind: 'alpha-mov' } | { kind: 'captions-on-color'; color: string }
  trim?: unknown
  duration?: number
  entitlements: { max_height: number; max_fps: number; watermark: boolean }
  idempotency_key?: string
}

export class EngineError extends Error {
  constructor(
    message: string,
    public status: number,
  ) {
    super(message)
  }
}

export function signRequest(token: string, ts: number, method: string, pathAndQuery: string, body: Uint8Array | string) {
  const bodyHash = crypto.createHash('sha256').update(body).digest('hex')
  const canonical = `v1\n${ts}\n${method.toUpperCase()}\n${pathAndQuery}\n${bodyHash}`
  return crypto.createHmac('sha256', token).update(canonical).digest('hex')
}

export class EngineClient {
  constructor(
    private baseUrl = process.env.VAAKYA_ENGINE_URL || 'http://127.0.0.1:8787',
    private token = process.env.VAAKYA_ENGINE_TOKEN || '',
  ) {}

  private async raw(method: string, p: string, body?: Uint8Array | string, headers: Record<string, string> = {}) {
    const ts = Math.floor(Date.now() / 1000)
    const sig = signRequest(this.token, ts, method, p, body ?? '')
    const res = await fetch(this.baseUrl + p, {
      method,
      body: body as BodyInit | undefined,
      headers: { 'x-vaakya-ts': String(ts), 'x-vaakya-sig': sig, ...headers },
    })
    if (!res.ok) throw new EngineError(`engine ${method} ${p} -> ${res.status}: ${await res.text()}`, res.status)
    return res
  }

  private async req<T>(method: string, p: string, body?: Uint8Array | string, headers: Record<string, string> = {}): Promise<T> {
    const res = await this.raw(method, p, body, headers)
    return JSON.parse(await res.text()) as T
  }

  private json<T>(method: string, p: string, body: unknown) {
    return this.req<T>(method, p, JSON.stringify(body), { 'content-type': 'application/json' })
  }

  health() {
    return fetch(this.baseUrl + '/health').then((r) => r.json() as Promise<{ ok: boolean; product: string; asr: string }>)
  }

  async uploadBytes(bytes: Uint8Array, filename: string): Promise<string> {
    const r = await this.req<{ media_path: string }>('POST', '/v1/media', bytes, {
      'x-filename': filename,
      'content-type': 'application/octet-stream',
    })
    return r.media_path
  }

  /** Store a user's brand font (TTF/OTF bytes); returns the font id renders use as the family. */
  uploadFont(bytes: Uint8Array) {
    return this.req<{ id: string; family: string }>('POST', '/v1/fonts/user', bytes, { 'content-type': 'application/octet-stream' })
  }

  async uploadFile(filePath: string): Promise<string> {
    const { readFile } = await import('node:fs/promises')
    const path = await import('node:path')
    return this.uploadBytes(new Uint8Array(await readFile(filePath)), path.basename(filePath))
  }

  /** Media probe: codec, duration, fps (VFR flag), rotation, HDR, warnings; 4xx when unreadable. */
  probe(mediaPath: string) {
    return this.json<{ duration: number; has_video: boolean; has_audio: boolean; warnings: string[] } & Record<string, unknown>>('POST', '/v1/probe', { media_path: mediaPath })
  }

  /** Render a multi-track timeline (video/audio/music/text/caption lanes) to a file. */
  createTimelineRender(body: unknown) {
    return this.json<{ id: string; status: string }>('POST', '/v1/timeline/renders', body)
  }

  createJob(job: JobRequest) {
    return this.json<{ id: string; status: string }>('POST', '/v1/jobs', job)
  }

  getJob(id: string) {
    return this.req<EngineJob>('GET', `/v1/jobs/${encodeURIComponent(id)}`)
  }

  /** Routed text task (engine /v1/text): transliterate_roman / translate / polish through the user's chain. */
  text(body: { task: 'transliterate_roman' | 'translate' | 'polish'; lines: string[]; source_lang: string; target_lang?: string | null; routing?: unknown; providers?: unknown[] }) {
    return this.json<{ lines: string[]; by: string; byok: boolean; errors: string[] }>('POST', '/v1/text', body)
  }
  romanize(text: string, lang: string) {
    return this.json<{ text: string }>('POST', '/v1/romanize', { text, lang })
  }

  segment(body: unknown) {
    return this.json<unknown[]>('POST', '/v1/segment', body)
  }

  exportCaptions(body: unknown) {
    return this.raw('POST', '/v1/export', JSON.stringify(body), { 'content-type': 'application/json' })
  }

  /** Auto Trim plan from an existing transcript (no ASR; cuts are proposals the user can restore). */
  trimPlan(body: { words: EngineWord[]; duration: number; lang?: string | null; params?: Record<string, unknown> }) {
    return this.json<{ duration: number; cuts: unknown[] }>('POST', '/v1/trim/plan', body)
  }

  trimToggle(body: unknown) {
    return this.json<unknown>('POST', '/v1/trim/toggle', body)
  }

  styles(q = '') {
    return this.req<{ count: number; groups: unknown[]; styles: unknown[] }>('GET', `/v1/styles${q ? `?q=${encodeURIComponent(q)}` : ''}`)
  }

  styleThumb(id: string) {
    return this.raw('GET', `/v1/styles/${encodeURIComponent(id)}.png`)
  }

  fonts(q = '', script = '') {
    const qs = new URLSearchParams()
    if (q) qs.set('q', q)
    if (script) qs.set('script', script)
    const s = qs.toString()
    return this.req<{ count: number; total: number; fonts: unknown[] }>('GET', `/v1/fonts${s ? `?${s}` : ''}`)
  }

  preview(body: unknown) {
    return this.raw('POST', '/v1/preview', JSON.stringify(body), { 'content-type': 'application/json' })
  }

  createRender(r: RenderRequest) {
    return this.json<{ id: string; status: string }>('POST', '/v1/renders', r)
  }

  getRender(id: string) {
    return this.req<{ id: string; status: string; error?: string | null; report?: unknown }>('GET', `/v1/renders/${encodeURIComponent(id)}`)
  }

  renderFile(id: string) {
    return this.raw('GET', `/v1/renders/${encodeURIComponent(id)}/file`)
  }
}
