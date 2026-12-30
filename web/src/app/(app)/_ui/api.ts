'use client'
/** Browser → Payload API helpers. Every UI action goes through here (real endpoints only). */

export class ApiError extends Error {
  constructor(
    message: string,
    public status: number,
    public body: Record<string, any> = {},
  ) {
    super(message)
  }
}

export function deviceId(): string {
  if (typeof window === 'undefined') return ''
  let id = localStorage.getItem('vk_device')
  if (!id) {
    id = crypto.randomUUID()
    localStorage.setItem('vk_device', id)
  }
  // readable by the server on the Google redirect (no secret: a random install id, stored only hashed)
  document.cookie = `vaakya_device=${id}; Path=/; SameSite=Lax; Max-Age=31536000`
  return id
}

export async function api<T = any>(path: string, opts: { method?: string; body?: unknown; raw?: BodyInit; headers?: Record<string, string> } = {}): Promise<T> {
  const headers: Record<string, string> = { 'x-device-id': deviceId(), ...(opts.headers ?? {}) }
  let body: BodyInit | undefined = opts.raw
  if (opts.body !== undefined) {
    headers['content-type'] = 'application/json'
    body = JSON.stringify(opts.body)
  }
  const res = await fetch(path.startsWith('/') ? path : `/api/${path}`, { method: opts.method ?? (body ? 'POST' : 'GET'), headers, body, credentials: 'same-origin' })
  const ct = res.headers.get('content-type') ?? ''
  const data = ct.includes('json') ? await res.json().catch(() => ({})) : await res.text()
  if (!res.ok) {
    const msg = (typeof data === 'object' && (data.error || data.errors?.[0]?.message)) || `Request failed (${res.status})`
    throw new ApiError(String(msg), res.status, typeof data === 'object' ? data : {})
  }
  return data as T
}

export async function download(path: string, body: unknown, fallbackName: string) {
  const res = await fetch(`/api/${path}`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) })
  if (!res.ok) {
    const j = await res.json().catch(() => ({}))
    throw new ApiError(j.error ?? 'Download failed', res.status, j)
  }
  const blob = await res.blob()
  const cd = res.headers.get('content-disposition') ?? ''
  const name = decodeURIComponent(/filename="([^"]+)"/.exec(cd)?.[1] ?? fallbackName)
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = name
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href), 4000)
  return name
}

export const fmtTime = (s: number) => {
  if (!Number.isFinite(s)) return '0:00.0'
  const m = Math.floor(s / 60)
  return `${m}:${(s - m * 60).toFixed(1).padStart(4, '0')}`
}
export const fmtBytes = (b: number) => (b >= 1024 ** 3 ? `${(b / 1024 ** 3).toFixed(1)} GB` : `${Math.round(b / 1024 ** 2)} MB`)
export const fmtMin = (sec: number) => `${Math.floor(sec / 60)}`
