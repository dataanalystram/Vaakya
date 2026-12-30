/**
 * Cloudflare Turnstile server-side validation (Siteverify).
 * Docs: https://developers.cloudflare.com/turnstile/get-started/server-side-validation/
 * Test keys (docs: https://developers.cloudflare.com/turnstile/troubleshooting/testing/):
 *   site 1x00000000000000000000AA (always passes)  · secret 1x0000000000000000000000000000000AA (always passes)
 *   secret 2x0000000000000000000000000000000AA (always fails) · token from test site keys: XXXX.DUMMY.TOKEN.XXXX
 * TURNSTILE_SECRET unset → verification is skipped ONLY outside production (local dev); in production
 * a missing secret fails closed.
 */
export const TURNSTILE_VERIFY_URL = process.env.TURNSTILE_VERIFY_URL || 'https://challenges.cloudflare.com/turnstile/v0/siteverify'

export type TurnstileResult = { ok: boolean; codes: string[]; skipped?: boolean }

export async function verifyTurnstile(token: string | undefined | null, ip?: string | null, expectedAction?: string): Promise<TurnstileResult> {
  const secret = process.env.TURNSTILE_SECRET
  if (!secret) {
    if (process.env.NODE_ENV === 'production') return { ok: false, codes: ['missing-input-secret'] }
    return { ok: true, codes: [], skipped: true }
  }
  if (!token || token.length > 2048) return { ok: false, codes: ['missing-input-response'] }
  const form = new URLSearchParams({ secret, response: token })
  if (ip) form.set('remoteip', ip)
  form.set('idempotency_key', crypto.randomUUID())
  try {
    const r = await fetch(TURNSTILE_VERIFY_URL, { method: 'POST', body: form })
    const j = (await r.json()) as { success: boolean; 'error-codes'?: string[]; action?: string }
    if (j.success && expectedAction && j.action && j.action !== expectedAction) return { ok: false, codes: ['action-mismatch'] }
    return { ok: Boolean(j.success), codes: j['error-codes'] ?? [] }
  } catch (e) {
    return { ok: false, codes: ['internal-error', String(e)] }
  }
}

export const turnstileSiteKey = () => process.env.NEXT_PUBLIC_TURNSTILE_SITE_KEY || process.env.TURNSTILE_SITE_KEY || ''
