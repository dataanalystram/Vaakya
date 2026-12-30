/**
 * Password hashing and policy.
 * - argon2id via WebAssembly (hash-wasm) so the same code runs on Node and Cloudflare Workers
 *   (no native modules). Parameters follow the OWASP Password Storage Cheat Sheet minimum
 *   (m = 19 MiB, t = 2, p = 1); stored as a PHC string so they can be raised later
 *   (needsRehash → transparently upgraded at next sign-in).
 * - Policy (NIST SP 800-63B): length 10–128, no composition rules, block common/breached
 *   passwords (bundled list + optional HIBP k-anonymity range check), block passwords containing
 *   the email name or the product name.
 */
import crypto from 'node:crypto'
import { argon2id, argon2Verify } from 'hash-wasm'
import { COMMON_PASSWORDS } from './common-passwords'

export const ARGON = { memorySize: 19456, iterations: 2, parallelism: 1, hashLength: 32 }

export async function hashPassword(pw: string): Promise<string> {
  return argon2id({ password: pw.normalize('NFKC'), salt: crypto.randomBytes(16), ...ARGON, outputType: 'encoded' })
}

export async function verifyPassword(pw: string, encoded: string | null | undefined): Promise<boolean> {
  if (!encoded) {
    // equalise timing when the account has no password
    await hashPassword(pw)
    return false
  }
  try {
    return await argon2Verify({ password: pw.normalize('NFKC'), hash: encoded })
  } catch {
    return false
  }
}

export function needsRehash(encoded: string) {
  const m = /\$argon2id\$v=19\$m=(\d+),t=(\d+),p=(\d+)\$/.exec(encoded)
  return !m || Number(m[1]) < ARGON.memorySize || Number(m[2]) < ARGON.iterations
}

export type PolicyResult = { ok: true } | { ok: false; reason: string }

export function checkPolicy(pw: string, email?: string): PolicyResult {
  const p = pw.normalize('NFKC')
  if ([...p].length < 10) return { ok: false, reason: 'Use at least 10 characters. A short phrase works well.' }
  if ([...p].length > 128) return { ok: false, reason: 'Use 128 characters or fewer.' }
  const lower = p.toLowerCase()
  if (COMMON_PASSWORDS.has(lower) || /^(.)\1+$/.test(p) || /^(0123456789|1234567890|abcdefghij|qwertyuiop)/.test(lower))
    return { ok: false, reason: 'That password is too common. Try a few unrelated words.' }
  const local = email?.split('@')[0]?.toLowerCase()
  if (local && local.length >= 4 && lower.includes(local)) return { ok: false, reason: "Don't use your email name in the password." }
  if (lower.includes('vaakya')) return { ok: false, reason: "Don't use the app's name in the password." }
  return { ok: true }
}

/**
 * Have I Been Pwned range API (k-anonymity: only the first 5 hex chars of the SHA-1 leave the
 * server). Free, no key. Enabled with HIBP_CHECK=1; fails open on network errors so sign-up never
 * breaks because a third party is down.
 */
export async function isBreached(pw: string, fetchImpl: typeof fetch = fetch): Promise<boolean> {
  if (process.env.HIBP_CHECK !== '1') return false
  const sha1 = crypto.createHash('sha1').update(pw.normalize('NFKC')).digest('hex').toUpperCase()
  try {
    const r = await fetchImpl(`https://api.pwnedpasswords.com/range/${sha1.slice(0, 5)}`, { headers: { 'Add-Padding': 'true' } })
    if (!r.ok) return false
    const body = await r.text()
    return body.split('\n').some((l) => {
      const [suffix, count] = l.trim().split(':')
      return suffix === sha1.slice(5) && Number(count) > 0
    })
  } catch {
    return false
  }
}
