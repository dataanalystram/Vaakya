/**
 * Fixed-window rate limits stored in the `rate-limits` collection (works across Worker isolates).
 * Keys are keyed hashes of (action, ip|email) so no raw identifiers are stored.
 */
import type { Payload } from 'payload'
import { keyedHash } from './crypto'

export const LIMITS = {
  'sign-in:ip': { max: 30, windowSec: 600 },
  'sign-in:email': { max: 10, windowSec: 600 },
  'sign-up:ip': { max: 10, windowSec: 3600 },
  'otp-send:email': { max: 5, windowSec: 900 },
  'otp-send:ip': { max: 20, windowSec: 900 },
  'otp-verify:ip': { max: 30, windowSec: 600 },
  'reset:email': { max: 3, windowSec: 900 },
  'reset:ip': { max: 10, windowSec: 900 },
  'verify-resend:user': { max: 3, windowSec: 900 },
  'mfa:ip': { max: 20, windowSec: 600 },
  'byok-test:user': { max: 20, windowSec: 600 },
  'api-key:create': { max: 10, windowSec: 3600 },
} as const
export type LimitName = keyof typeof LIMITS

export async function hit(payload: Payload, name: LimitName, subject: string, now = new Date()): Promise<{ ok: boolean; retryAfter: number }> {
  const { max, windowSec } = LIMITS[name]
  const key = `${name}:${keyedHash('rl', subject.toLowerCase())}`
  const found = await payload.find({ collection: 'rate-limits', where: { key: { equals: key } }, limit: 1, depth: 0, overrideAccess: true })
  const doc = found.docs[0]
  const t = now.getTime()
  if (!doc || t - new Date(doc.windowStart as string).getTime() >= windowSec * 1000) {
    if (doc) await payload.update({ collection: 'rate-limits', id: doc.id, data: { count: 1, windowStart: now.toISOString() }, overrideAccess: true })
    else {
      try {
        await payload.create({ collection: 'rate-limits', data: { key, count: 1, windowStart: now.toISOString() }, overrideAccess: true })
      } catch {
        return hit(payload, name, subject, now) // lost a unique race: count against the winner's row
      }
    }
    return { ok: true, retryAfter: 0 }
  }
  const count = Number(doc.count) + 1
  await payload.update({ collection: 'rate-limits', id: doc.id, data: { count }, overrideAccess: true })
  const retryAfter = Math.ceil((new Date(doc.windowStart as string).getTime() + windowSec * 1000 - t) / 1000)
  return { ok: count <= max, retryAfter }
}
