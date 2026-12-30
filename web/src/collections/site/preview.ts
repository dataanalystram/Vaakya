/** Draft preview / live preview entry point (app/(site)/preview/route.ts checks the secret). */
export function previewUrl(path: string): string {
  const base = process.env.NEXT_PUBLIC_SITE_URL || ''
  const secret = process.env.PREVIEW_SECRET || process.env.PAYLOAD_SECRET || ''
  const qs = new URLSearchParams({ path, secret: secret ? hashSecret(secret) : '' })
  return `${base}/preview?${qs.toString()}`
}

/** Not the secret itself in URLs: a short stable digest (FNV-1a) of it. Runs on Workers (no node:crypto needed). */
export function hashSecret(s: string): string {
  let h = 0x811c9dc5
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i)
    h = Math.imul(h, 0x01000193) >>> 0
  }
  return 'p' + h.toString(36) + s.length.toString(36)
}
