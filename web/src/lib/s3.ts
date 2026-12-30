/**
 * Minimal AWS Signature V4 for R2's S3 API (no SDK; runs on Node and Workers via node:crypto).
 * Used so browsers upload video parts straight to R2 with presigned URLs — media never passes
 * through a Worker (100 MB request-body limit). Server-side calls (create/list/complete/abort) are
 * small XML requests signed with headers.
 * Env: R2_ACCOUNT_ID, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, R2_BUCKET (S3 API token from the R2 dashboard).
 */
import crypto from 'node:crypto'

export interface S3Cfg {
  endpoint: string // https://<account>.r2.cloudflarestorage.com
  bucket: string
  accessKeyId: string
  secretAccessKey: string
  region: string // R2: "auto"
}

export function r2Config(): S3Cfg | null {
  const { R2_ACCOUNT_ID, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, R2_BUCKET } = process.env
  if (!R2_ACCOUNT_ID || !R2_ACCESS_KEY_ID || !R2_SECRET_ACCESS_KEY || !R2_BUCKET) return null
  return { endpoint: process.env.R2_ENDPOINT || `https://${R2_ACCOUNT_ID}.r2.cloudflarestorage.com`, bucket: R2_BUCKET, accessKeyId: R2_ACCESS_KEY_ID, secretAccessKey: R2_SECRET_ACCESS_KEY, region: 'auto' }
}

const sha = (s: string | Buffer) => crypto.createHash('sha256').update(s).digest('hex')
const hmac = (k: Buffer | string, s: string) => crypto.createHmac('sha256', k).update(s).digest()
const enc = (s: string) => encodeURIComponent(s).replace(/[!'()*]/g, (c) => '%' + c.charCodeAt(0).toString(16).toUpperCase())
const encPath = (key: string) => key.split('/').map(enc).join('/')

function signingKey(secret: string, date: string, region: string) {
  return hmac(hmac(hmac(hmac('AWS4' + secret, date), region), 's3'), 'aws4_request')
}

const amzDate = (d: Date) => d.toISOString().replace(/[:-]|\.\d{3}/g, '')

function canonicalQuery(q: Record<string, string>) {
  return Object.keys(q)
    .sort()
    .map((k) => `${enc(k)}=${enc(q[k])}`)
    .join('&')
}

/** Presigned URL (query-string auth). */
export function presign(cfg: S3Cfg, method: string, key: string, query: Record<string, string> = {}, expires = 3600, now = new Date(), host?: string) {
  const u = new URL(cfg.endpoint)
  const h = host ?? u.host
  const t = amzDate(now)
  const day = t.slice(0, 8)
  const scope = `${day}/${cfg.region}/s3/aws4_request`
  const path = cfg.bucket ? `/${cfg.bucket}/${encPath(key)}` : `/${encPath(key)}`
  const q: Record<string, string> = {
    ...query,
    'X-Amz-Algorithm': 'AWS4-HMAC-SHA256',
    'X-Amz-Credential': `${cfg.accessKeyId}/${scope}`,
    'X-Amz-Date': t,
    'X-Amz-Expires': String(expires),
    'X-Amz-SignedHeaders': 'host',
  }
  const creq = [method, path, canonicalQuery(q), `host:${h}\n`, 'host', 'UNSIGNED-PAYLOAD'].join('\n')
  const sts = ['AWS4-HMAC-SHA256', t, scope, sha(creq)].join('\n')
  const sig = crypto.createHmac('sha256', signingKey(cfg.secretAccessKey, day, cfg.region)).update(sts).digest('hex')
  return `${u.protocol}//${h}${path}?${canonicalQuery(q)}&X-Amz-Signature=${sig}`
}

/** Header-signed request (server side). */
export async function s3fetch(cfg: S3Cfg, method: string, key: string, query: Record<string, string> = {}, body = '', now = new Date()) {
  const u = new URL(cfg.endpoint)
  const t = amzDate(now)
  const day = t.slice(0, 8)
  const scope = `${day}/${cfg.region}/s3/aws4_request`
  const path = `/${cfg.bucket}/${encPath(key)}`
  const ph = sha(body)
  const headers: Record<string, string> = { host: u.host, 'x-amz-content-sha256': ph, 'x-amz-date': t }
  const signed = Object.keys(headers).sort()
  const creq = [method, path, canonicalQuery(query), signed.map((k) => `${k}:${headers[k]}\n`).join(''), signed.join(';'), ph].join('\n')
  const sts = ['AWS4-HMAC-SHA256', t, scope, sha(creq)].join('\n')
  const sig = crypto.createHmac('sha256', signingKey(cfg.secretAccessKey, day, cfg.region)).update(sts).digest('hex')
  const qs = canonicalQuery(query)
  const res = await fetch(`${cfg.endpoint}${path}${qs ? `?${qs}` : ''}`, {
    method,
    body: body || undefined,
    headers: { ...headers, authorization: `AWS4-HMAC-SHA256 Credential=${cfg.accessKeyId}/${scope}, SignedHeaders=${signed.join(';')}, Signature=${sig}` },
  })
  const text = await res.text()
  if (!res.ok) throw new Error(`R2 ${method} ${res.status}: ${text.slice(0, 300)}`)
  return text
}

const tag = (xml: string, name: string) => [...xml.matchAll(new RegExp(`<${name}>([^<]*)</${name}>`, 'g'))].map((m) => m[1])

export async function createMultipart(cfg: S3Cfg, key: string, contentType: string) {
  void contentType
  const xml = await s3fetch(cfg, 'POST', key, { uploads: '' })
  return tag(xml, 'UploadId')[0]
}
export async function listParts(cfg: S3Cfg, key: string, uploadId: string) {
  const xml = await s3fetch(cfg, 'GET', key, { uploadId })
  const nums = tag(xml, 'PartNumber').map(Number)
  const etags = tag(xml, 'ETag').map((e) => e.replace(/&quot;/g, '"'))
  return nums.map((n, i) => ({ n, etag: etags[i] }))
}
export async function completeMultipart(cfg: S3Cfg, key: string, uploadId: string, parts: { n: number; etag: string }[]) {
  const body = `<CompleteMultipartUpload>${parts
    .sort((a, b) => a.n - b.n)
    .map((p) => `<Part><PartNumber>${p.n}</PartNumber><ETag>${p.etag.replace(/"/g, '&quot;')}</ETag></Part>`)
    .join('')}</CompleteMultipartUpload>`
  return s3fetch(cfg, 'POST', key, { uploadId }, body)
}
export async function abortMultipart(cfg: S3Cfg, key: string, uploadId: string) {
  return s3fetch(cfg, 'DELETE', key, { uploadId })
}
