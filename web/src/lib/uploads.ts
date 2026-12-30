/**
 * Resumable multipart uploads for multi-GB files.
 *  - Client: POST /api/media-uploads {filename,size,mime} → {id, partSize, totalParts, received[]};
 *    PUT /api/media-uploads/:id/parts/:n (raw bytes, n = 1..totalParts) in any order / in parallel;
 *    GET /api/media-uploads/:id to resume (lists received parts); POST /api/media-uploads/:id/complete.
 *  - Backends: `local` (dev/self-host; parts PUT to this server, stored under ENGINE_MEDIA_ROOT so the
 *    engine reads the assembled file directly) and `r2` (production; the browser PUTs each part straight
 *    to R2 with presigned S3 URLs from GET /api/media-uploads/:id/part-urls — media never passes through a
 *    Worker; resume uses ListParts). R2 path NOT TESTED against real R2 (not enabled on the account yet);
 *    the SigV4 signer is unit-tested against AWS's published example.
 *  - Quota: storage used + this file must fit the plan quota; single-file and duration caps per plan.
 *  - After assembly the engine probes the file (codec, VFR, rotation, HDR, duration) and the upload is
 *    rejected with a clear message when it cannot be processed.
 */
import type { Payload } from 'payload'
import { EngineClient } from './engine'
import { storageSummary } from './storage'
import { abortMultipart, completeMultipart, createMultipart, listParts, presign, r2Config } from './s3'

/** 64 MiB parts (pricing/infra decision); R2/S3 minimum is 5 MiB except the last part. */
export const partSize = (direct = false) => Math.max(direct ? 5 * 1024 * 1024 : 64 * 1024, Number(process.env.UPLOAD_PART_SIZE) || 64 * 1024 * 1024)
/** Hard technical cap on media length (captioning is additionally limited by the minutes pool). */
export const MAX_MEDIA_HOURS = () => Number(process.env.MAX_MEDIA_HOURS) || 6
export const MAX_PARTS = 10_000

export class UploadError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
  ) {
    super(message)
  }
}

const ALLOWED = /^(video|audio)\//
const EXT_OK = /\.(mp4|m4v|mov|mkv|webm|avi|mts|m2ts|3gp|mp3|m4a|aac|wav|flac|ogg|opus)$/i

export function safeName(name: string) {
  return name.normalize('NFKC').replace(/[^\p{L}\p{N}._-]+/gu, '_').replace(/^\.+/, '').slice(-80) || 'file'
}

async function mediaRoot() {
  const path = await import('node:path')
  return path.resolve(process.env.ENGINE_MEDIA_ROOT || process.env.VAAKYA_MEDIA_ROOT || 'engine-media')
}


export async function createUpload(payload: Payload, userId: string | number, input: { filename?: unknown; size?: unknown; mime?: unknown }) {
  const filename = safeName(String(input.filename ?? ''))
  const size = Number(input.size)
  const mime = String(input.mime ?? '')
  if (!Number.isFinite(size) || size <= 0) throw new UploadError(400, 'bad-size', 'Empty file.')
  if (!(ALLOWED.test(mime) || EXT_OK.test(filename))) throw new UploadError(415, 'unsupported-type', 'Only video or audio files can be uploaded.')
  const s = await storageSummary(payload, userId)
  if (size > s.maxFileBytes) throw new UploadError(413, 'file-too-large', `This file is larger than your plan allows (${Math.round(s.maxFileBytes / 1024 ** 3)} GB per file).`)
  if (s.usedBytes + size > s.quotaBytes)
    throw new UploadError(507, 'quota-exceeded', `Not enough storage: ${fmt(s.quotaBytes - s.usedBytes)} free of ${fmt(s.quotaBytes)}. Delete old projects or upgrade.`)
  const bucket = r2Config()
  const PART_SIZE = partSize(Boolean(bucket))
  const totalParts = Math.max(1, Math.ceil(size / PART_SIZE))
  if (totalParts > MAX_PARTS) throw new UploadError(413, 'file-too-large', 'File is too large.')
  const doc = await payload.create({
    collection: 'uploads',
    overrideAccess: true,
    data: {
      user: userId as never,
      filename,
      mime,
      size,
      partSize: PART_SIZE,
      totalParts,
      parts: [],
      backend: bucket ? 'r2' : 'local',
      status: 'uploading',
      expiresAt: new Date(Date.now() + s.retentionDays * 86400_000).toISOString(),
    },
  })
  const objectKey = `u/${userId}/${doc.id}-${filename}`
  const data: Record<string, unknown> = { objectKey }
  if (bucket) data.r2UploadId = await createMultipart(bucket, objectKey, mime)
  await payload.update({ collection: 'uploads', id: doc.id, overrideAccess: true, data: data as never })
  return { id: doc.id, partSize: PART_SIZE, totalParts, received: [] as number[], direct: Boolean(bucket) }
}

/** Presigned part URLs for direct-to-R2 upload (production). */
export async function partUrls(payload: Payload, userId: string | number, id: string, parts: number[]) {
  const d = await own(payload, userId, id)
  const cfg = r2Config()
  if (d.backend !== 'r2' || !cfg) throw new UploadError(409, 'not-direct', 'This upload goes through the app server.')
  return parts
    .filter((n) => Number.isInteger(n) && n >= 1 && n <= d.totalParts)
    .slice(0, 100)
    .map((n) => ({ n, url: presign(cfg, 'PUT', d.objectKey, { partNumber: String(n), uploadId: d.r2UploadId }, 3600) }))
}

async function own(payload: Payload, userId: string | number, id: string) {
  const r = await payload.find({ collection: 'uploads', where: { and: [{ id: { equals: id } }, { user: { equals: userId } }] }, limit: 1, depth: 0, overrideAccess: true })
  const d = r.docs[0]
  if (!d) throw new UploadError(404, 'not-found', 'Upload not found.')
  return d as Record<string, any> & { id: string | number }
}

export async function uploadStatus(payload: Payload, userId: string | number, id: string) {
  const d = await own(payload, userId, id)
  const cfg = r2Config()
  const received =
    d.backend === 'r2' && cfg && d.status === 'uploading'
      ? (await listParts(cfg, d.objectKey, d.r2UploadId)).map((p) => p.n).sort((a, b) => a - b)
      : ((d.parts as { n: number }[]) ?? []).map((p) => p.n).sort((a, b) => a - b)
  return { id: d.id, status: d.status, filename: d.filename, size: d.size, partSize: d.partSize, totalParts: d.totalParts, received, probe: d.probe ?? null, error: d.error ?? null, enginePath: d.enginePath ?? null }
}

export async function putPart(payload: Payload, userId: string | number, id: string, n: number, body: Uint8Array) {
  const d = await own(payload, userId, id)
  if (d.status !== 'uploading') throw new UploadError(409, 'not-uploading', 'This upload is already finished.')
  if (!Number.isInteger(n) || n < 1 || n > d.totalParts) throw new UploadError(400, 'bad-part', 'Bad part number.')
  const expected = n < d.totalParts ? d.partSize : d.size - d.partSize * (d.totalParts - 1)
  if (body.byteLength !== expected) throw new UploadError(400, 'bad-part-size', `Part ${n} should be ${expected} bytes, got ${body.byteLength}.`)
  let etag = ''
  if (d.backend === 'r2') {
    throw new UploadError(409, 'direct-upload', 'Upload this part straight to storage with the presigned URL.')
  } else {
    const fs = await import('node:fs/promises')
    const path = await import('node:path')
    const dir = path.join(await mediaRoot(), '.parts', String(d.id))
    await fs.mkdir(dir, { recursive: true })
    const tmp = path.join(dir, `${n}.tmp`)
    await fs.writeFile(tmp, body)
    await fs.rename(tmp, path.join(dir, `${n}.part`)) // atomic: a crash never leaves a half part
    etag = `local-${n}`
  }
  // re-read and merge so parallel parts don't overwrite each other's records
  const fresh = await own(payload, userId, id)
  const parts = ((fresh.parts as { n: number; size: number; etag: string }[]) ?? []).filter((p) => p.n !== n)
  parts.push({ n, size: body.byteLength, etag })
  await payload.update({ collection: 'uploads', id: d.id, overrideAccess: true, data: { parts } as never })
  return { n, received: parts.length, totalParts: d.totalParts }
}

export async function completeUpload(payload: Payload, userId: string | number, id: string, engine = new EngineClient()) {
  const d = await own(payload, userId, id)
  if (d.status === 'complete') return uploadStatus(payload, userId, id)
  if (d.status !== 'uploading') throw new UploadError(409, 'not-uploading', 'This upload was cancelled.')
  // parts can arrive in parallel; the local backend's files on disk are the truth
  let have = new Set<number>(Array.from({ length: d.totalParts }, (_, i) => i + 1)) // r2: checked via ListParts below
  if (d.backend !== 'r2') {
    const fs = await import('node:fs/promises')
    const path = await import('node:path')
    const dir = path.join(await mediaRoot(), '.parts', String(d.id))
    const files = await fs.readdir(dir).catch(() => [] as string[])
    have = new Set(files.filter((f) => f.endsWith('.part')).map((f) => Number(f.split('.')[0])))
  }
  const missing: number[] = []
  for (let i = 1; i <= d.totalParts; i++) if (!have.has(i)) missing.push(i)
  if (missing.length) throw new UploadError(409, 'missing-parts', `Upload incomplete: ${missing.length} part(s) missing (first: ${missing[0]}).`)
  let enginePath: string
  if (d.backend === 'r2') {
    const cfg = r2Config()!
    const parts = await listParts(cfg, d.objectKey, d.r2UploadId)
    if (parts.length < d.totalParts) throw new UploadError(409, 'missing-parts', `Upload incomplete: ${d.totalParts - parts.length} part(s) missing.`)
    await completeMultipart(cfg, d.objectKey, d.r2UploadId, parts)
    enginePath = `r2://${d.objectKey}` // the engine container pulls it from R2 (docs/DEPLOY_CLOUDFLARE.md)
  } else {
    const fs = await import('node:fs')
    const fsp = await import('node:fs/promises')
    const path = await import('node:path')
    const root = await mediaRoot()
    const dir = path.join(root, '.parts', String(d.id))
    const rel = path.join('u', String(userId), `${d.id}-${d.filename}`)
    const out = path.join(root, rel)
    await fsp.mkdir(path.dirname(out), { recursive: true })
    const ws = fs.createWriteStream(out + '.assembling')
    for (let i = 1; i <= d.totalParts; i++) {
      await new Promise<void>((resolve, reject) => {
        const rs = fs.createReadStream(path.join(dir, `${i}.part`))
        rs.on('error', reject)
        rs.on('end', resolve)
        rs.pipe(ws, { end: false })
      })
    }
    await new Promise<void>((resolve, reject) => ws.end((e?: Error | null) => (e ? reject(e) : resolve())))
    const st = await fsp.stat(out + '.assembling')
    if (st.size !== d.size) throw new UploadError(500, 'assembly-failed', 'Upload could not be assembled.')
    await fsp.rename(out + '.assembling', out)
    await fsp.rm(dir, { recursive: true, force: true })
    enginePath = rel
  }
  // probe through the engine: refuses unsupported codecs, flags VFR/rotation/HDR, enforces duration cap
  let probe: Record<string, any> | null = null
  let error: string | null = null
  try {
    probe = (await engine.probe(enginePath)) as Record<string, any>
    if (probe.duration > MAX_MEDIA_HOURS() * 3600) error = `This file is ${Math.round(probe.duration / 3600)} h long; the limit is ${MAX_MEDIA_HOURS()} h per file. Split it into parts.`
  } catch (e) {
    const msg = String((e as Error).message || e)
    error = /unsupported|no audio|invalid|could not/i.test(msg) ? `We can't read this file: ${msg.replace(/^.*?:\s*\{?"?error"?:?\s*"?/, '').replace(/"?\}?$/, '')}` : 'We could not check this file. Please try again.'
  }
  await payload.update({
    collection: 'uploads',
    id: d.id,
    overrideAccess: true,
    data: { status: error ? 'rejected' : 'complete', enginePath, probe: probe as never, error } as never,
  })
  if (error) throw new UploadError(422, 'unsupported-media', error)
  return uploadStatus(payload, userId, id)
}

export async function abortUpload(payload: Payload, userId: string | number, id: string) {
  const d = await own(payload, userId, id)
  const cfg = r2Config()
  if (d.backend === 'r2' && d.status === 'uploading' && cfg) {
    await abortMultipart(cfg, d.objectKey, d.r2UploadId)
  } else {
    const fs = await import('node:fs/promises')
    const path = await import('node:path')
    await fs.rm(path.join(await mediaRoot(), '.parts', String(d.id)), { recursive: true, force: true })
  }
  await payload.update({ collection: 'uploads', id: d.id, overrideAccess: true, data: { status: 'aborted' } })
  return { aborted: true }
}

function fmt(b: number) {
  if (b >= 1024 ** 3) return `${(b / 1024 ** 3).toFixed(1)} GB`
  return `${Math.max(0, Math.round(b / 1024 ** 2))} MB`
}
