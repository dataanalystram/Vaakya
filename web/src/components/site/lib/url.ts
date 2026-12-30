export function siteOrigin(settings?: { siteUrl?: string | null }): string {
  const v = process.env.NEXT_PUBLIC_SITE_URL || settings?.siteUrl || 'http://localhost:3000'
  return v.replace(/\/+$/, '')
}
export const absolute = (origin: string, path: string) => (/^https?:\/\//.test(path) ? path : origin + (path.startsWith('/') ? path : '/' + path))

/** Media URL from an upload doc (local /api/... or R2/public URL). */
export function mediaUrl(m: unknown): string | null {
  if (!m || typeof m !== 'object') return null
  const url = (m as { url?: string }).url
  return url || null
}

export const isExternal = (href: string) => /^https?:\/\//.test(href) || href.startsWith('mailto:')

export function formatInr(paise: number): string {
  const r = paise / 100
  return '₹' + (Number.isInteger(r) ? r.toLocaleString('en-IN') : r.toLocaleString('en-IN', { minimumFractionDigits: 2 }))
}

export function formatDate(d?: string | null, locale = 'en-IN'): string {
  if (!d) return ''
  return new Date(d).toLocaleDateString(locale, { year: 'numeric', month: 'short', day: 'numeric', timeZone: 'UTC' })
}

/** RFC 3339 / ISO-8601 UTC string built from UTC parts (independent of any runtime Date.prototype.toISOString quirks). */
export function iso(v?: string | number | Date | null): string | undefined {
  if (v === null || v === undefined || v === '') return undefined
  const d = v instanceof Date ? v : new Date(v)
  if (Number.isNaN(d.getTime())) return undefined
  const p = (n: number, w = 2) => String(n).padStart(w, '0')
  return `${d.getUTCFullYear()}-${p(d.getUTCMonth() + 1)}-${p(d.getUTCDate())}T${p(d.getUTCHours())}:${p(d.getUTCMinutes())}:${p(d.getUTCSeconds())}Z`
}
