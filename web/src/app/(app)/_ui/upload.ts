'use client'
/**
 * Resumable multipart upload to /api/media-uploads (lib/uploads.ts). Parts go in parallel (3 at a time);
 * the upload id is remembered per file (name+size+mtime) in localStorage, so a reload or a dropped
 * connection resumes from the parts the server already has. Production (R2): each part is PUT straight
 * to storage with a presigned URL from /api/media-uploads/:id/part-urls.
 */
import { api, deviceId } from './api'

export type UploadProgress = { sent: number; total: number; parts: number; partsDone: number; resumed: boolean }
export type UploadResult = { id: number | string; enginePath: string | null; probe: Record<string, any> | null }

const key = (f: File, kind: string) => `vk_up:${kind}:${f.name}:${f.size}:${f.lastModified}`

export async function resumableUpload(file: File, opts: { kind?: string; onProgress?: (p: UploadProgress) => void; signal?: AbortSignal; concurrency?: number } = {}): Promise<UploadResult> {
  const kind = opts.kind ?? 'media'
  const k = key(file, kind)
  let state: { id: number | string; partSize: number; totalParts: number; received: number[]; direct: boolean } | null = null
  let resumed = false
  const saved = localStorage.getItem(k)
  if (saved) {
    try {
      const s = await api(`media-uploads/${saved}`)
      if (s.status === 'complete') return { id: s.id, enginePath: s.enginePath, probe: s.probe }
      if (s.status === 'uploading') {
        state = { id: s.id, partSize: s.partSize, totalParts: s.totalParts, received: s.received, direct: false }
        resumed = s.received.length > 0
      }
    } catch {
      localStorage.removeItem(k)
    }
  }
  if (!state) {
    state = await api('media-uploads', { body: { filename: file.name, size: file.size, mime: file.type || 'application/octet-stream' } })
    localStorage.setItem(k, String(state!.id))
  }
  const st = state!
  const have = new Set(st.received)
  const todo = Array.from({ length: st.totalParts }, (_, i) => i + 1).filter((n) => !have.has(n))
  let sent = [...have].reduce((a, n) => a + partLen(n, st.partSize, st.totalParts, file.size), 0)
  let done = have.size
  const report = () => opts.onProgress?.({ sent, total: file.size, parts: st.totalParts, partsDone: done, resumed })
  report()

  // presigned URLs (R2) are fetched lazily in batches; local backend PUTs to the app
  const urls = new Map<number, string>()
  const urlFor = async (n: number) => {
    if (!st.direct) return `/api/media-uploads/${st.id}/parts/${n}`
    if (!urls.has(n)) {
      const batch = todo.filter((x) => x >= n).slice(0, 50)
      const r = await api(`media-uploads/${st.id}/part-urls?parts=${batch.join(',')}`)
      for (const u of r.urls) urls.set(u.n, u.url)
    }
    return urls.get(n)!
  }

  const queue = [...todo]
  const worker = async () => {
    while (queue.length) {
      if (opts.signal?.aborted) throw new DOMException('Upload paused', 'AbortError')
      const n = queue.shift()!
      const start = (n - 1) * st.partSize
      const blob = file.slice(start, Math.min(file.size, start + st.partSize))
      let attempt = 0
      for (;;) {
        try {
          const res = await fetch(await urlFor(n), { method: 'PUT', body: blob, headers: st.direct ? {} : { 'x-device-id': deviceId() }, signal: opts.signal, credentials: st.direct ? 'omit' : 'same-origin' })
          if (!res.ok) {
            const j = await res.json().catch(() => ({}))
            throw Object.assign(new Error(j.error || `Part ${n} failed (${res.status})`), { status: res.status })
          }
          break
        } catch (e) {
          const status = (e as { status?: number }).status ?? 0
          if ((e as Error).name === 'AbortError' || (status >= 400 && status < 500 && status !== 408 && status !== 429) || ++attempt >= 4) throw e
          await new Promise((r) => setTimeout(r, 600 * 2 ** attempt))
        }
      }
      sent += blob.size
      done++
      report()
    }
  }
  await Promise.all(Array.from({ length: Math.min(opts.concurrency ?? 3, Math.max(1, todo.length)) }, worker))
  const r = await api(`media-uploads/${st.id}/complete`, { method: 'POST' })
  localStorage.removeItem(k)
  return { id: r.id, enginePath: r.enginePath, probe: r.probe }
}

function partLen(n: number, size: number, total: number, fileSize: number) {
  return n < total ? size : fileSize - size * (total - 1)
}

/**
 * Captioning only needs the sound: decode the file in the browser and send 16 kHz mono WAV
 * (≈ 1.9 MB per minute) so captions can start before a multi-GB video has finished uploading.
 * Returns null when the browser can't decode it (then the server extracts audio from the video).
 */
export async function extractAudio(file: File, onStage?: (s: string) => void): Promise<File | null> {
  if (file.size > 1.5 * 1024 ** 3) return null // decodeAudioData needs the whole file in memory
  try {
    onStage?.('Reading the sound track…')
    const buf = await file.arrayBuffer()
    const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext
    const ctx = new AC()
    const decoded = await ctx.decodeAudioData(buf)
    void ctx.close()
    onStage?.('Making a light audio copy for captions…')
    const rate = 16000
    const off = new OfflineAudioContext(1, Math.max(1, Math.ceil(decoded.duration * rate)), rate)
    const src = off.createBufferSource()
    src.buffer = decoded
    src.connect(off.destination)
    src.start()
    const out = await off.startRendering()
    const wav = encodeWav(out.getChannelData(0), rate)
    return new File([wav], file.name.replace(/\.[^.]+$/, '') + '.captions.wav', { type: 'audio/wav' })
  } catch {
    return null
  }
}

function encodeWav(pcm: Float32Array, rate: number): ArrayBuffer {
  const b = new ArrayBuffer(44 + pcm.length * 2)
  const v = new DataView(b)
  const w = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)))
  w(0, 'RIFF')
  v.setUint32(4, 36 + pcm.length * 2, true)
  w(8, 'WAVE')
  w(12, 'fmt ')
  v.setUint32(16, 16, true)
  v.setUint16(20, 1, true)
  v.setUint16(22, 1, true)
  v.setUint32(24, rate, true)
  v.setUint32(28, rate * 2, true)
  v.setUint16(32, 2, true)
  v.setUint16(34, 16, true)
  w(36, 'data')
  v.setUint32(40, pcm.length * 2, true)
  for (let i = 0; i < pcm.length; i++) {
    const s = Math.max(-1, Math.min(1, pcm[i]))
    v.setInt16(44 + i * 2, s < 0 ? s * 0x8000 : s * 0x7fff, true)
  }
  return b
}
