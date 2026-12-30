/**
 * Outgoing email through a small adapter so the transport can change without touching auth code.
 *   EMAIL_ADAPTER=console (default outside production): logs and keeps the last messages in memory
 *     (and exposes them at /api/dev/outbox when DEV_OUTBOX=1 and NODE_ENV!=production) for tests.
 *   EMAIL_ADAPTER=resend: HTTPS POST to a Resend-compatible API (EMAIL_API_URL, EMAIL_API_KEY).
 *     Placeholder: not called anywhere in tests; no paid API is used in Stage B.
 *   Cloudflare Email Routing's send_email binding only delivers to verified addresses, so it is not
 *   suitable for customer mail; see docs/DEPLOY_CLOUDFLARE.md.
 */
import { PRODUCT_NAME } from '../product'

export interface Mail {
  to: string
  subject: string
  text: string
  html?: string
  tag?: string
}

const g = globalThis as unknown as { __vaakyaOutbox?: (Mail & { at: string })[] }
export const outbox = (g.__vaakyaOutbox ??= [])

export async function sendMail(m: Mail): Promise<void> {
  const adapter = process.env.EMAIL_ADAPTER || 'console'
  if (adapter === 'resend') {
    const url = process.env.EMAIL_API_URL || 'https://api.resend.com/emails'
    const key = process.env.EMAIL_API_KEY
    if (!key) throw new Error('EMAIL_API_KEY missing')
    const r = await fetch(url, {
      method: 'POST',
      headers: { authorization: `Bearer ${key}`, 'content-type': 'application/json' },
      body: JSON.stringify({ from: process.env.EMAIL_FROM || `${PRODUCT_NAME} <no-reply@example.com>`, to: [m.to], subject: m.subject, text: m.text, html: m.html }),
    })
    if (!r.ok) throw new Error(`email send failed ${r.status}`)
    return
  }
  outbox.push({ ...m, at: new Date().toISOString() })
  if (outbox.length > 200) outbox.splice(0, outbox.length - 200)
  if (process.env.NODE_ENV !== 'test' && process.env.VITEST !== 'true') console.log(`[email:${m.tag ?? 'mail'}] to=${m.to} subject="${m.subject}"\n${m.text}`)
}

const appUrl = () => (process.env.APP_URL || 'http://localhost:3000').replace(/\/$/, '')

export const templates = {
  code: (code: string) => ({
    subject: `${code} is your ${PRODUCT_NAME} sign-in code`,
    text: `Your sign-in code is ${code}\n\nIt works for 10 minutes. If you didn't ask for it, you can ignore this email — nobody can sign in without the code.`,
    tag: 'otp',
  }),
  verify: (token: string) => ({
    subject: `Confirm your email for ${PRODUCT_NAME}`,
    text: `Tap to confirm your email:\n${appUrl()}/verify-email?token=${encodeURIComponent(token)}\n\nThe link works for 24 hours.`,
    tag: 'verify',
  }),
  reset: (token: string) => ({
    subject: `Reset your ${PRODUCT_NAME} password`,
    text: `Someone (hopefully you) asked to reset your password.\n${appUrl()}/reset-password?token=${encodeURIComponent(token)}\n\nThe link works for 30 minutes and only once. If it wasn't you, ignore this email; your password stays the same.`,
    tag: 'reset',
  }),
  passwordChanged: () => ({
    subject: `Your ${PRODUCT_NAME} password was changed`,
    text: `Your password was just changed and other devices were signed out. If this wasn't you, reset your password now: ${appUrl()}/forgot-password`,
    tag: 'pw-changed',
  }),
  lockout: () => ({
    subject: `Sign-in paused on your ${PRODUCT_NAME} account`,
    text: `We paused password sign-in for 15 minutes after several wrong passwords. You can still sign in with an email code, or reset your password: ${appUrl()}/forgot-password`,
    tag: 'lockout',
  }),
}
