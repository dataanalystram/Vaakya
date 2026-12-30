/**
 * Envelope encryption for user-supplied AI keys.
 *   KEK: BYOK_KEK env (base64, 32 bytes; generate with `openssl rand -base64 32`); falls back to a key
 *        derived from PAYLOAD_SECRET only outside production. Rotate by adding the new key as BYOK_KEK
 *        and the old one as BYOK_KEK_OLD (decrypt tries both).
 *   DEK: random 32 bytes per stored key; data AES-256-GCM with the DEK; the DEK wrapped with the KEK
 *        (AES-256-GCM) and stored next to it. Nothing reversible is ever logged or returned.
 */
import crypto from 'node:crypto'

function kek(name = 'BYOK_KEK'): Buffer | null {
  const v = process.env[name]
  if (v) {
    const b = Buffer.from(v, 'base64')
    if (b.length !== 32) throw new Error(`${name} must be 32 bytes (base64)`)
    return b
  }
  if (name !== 'BYOK_KEK') return null
  if (process.env.NODE_ENV === 'production') throw new Error('BYOK_KEK is required in production')
  return crypto.createHash('sha256').update(`byok-dev-kek:${process.env.PAYLOAD_SECRET || 'dev'}`).digest()
}

const gcm = (key: Buffer, plain: Buffer) => {
  const iv = crypto.randomBytes(12)
  const c = crypto.createCipheriv('aes-256-gcm', key, iv)
  const body = Buffer.concat([c.update(plain), c.final()])
  return Buffer.concat([iv, c.getAuthTag(), body]).toString('base64url')
}
const ungcm = (key: Buffer, box: string) => {
  const b = Buffer.from(box, 'base64url')
  const d = crypto.createDecipheriv('aes-256-gcm', key, b.subarray(0, 12))
  d.setAuthTag(b.subarray(12, 28))
  return Buffer.concat([d.update(b.subarray(28)), d.final()])
}

export function seal(secret: string): string {
  const dek = crypto.randomBytes(32)
  return `env1.${gcm(kek()!, dek)}.${gcm(dek, Buffer.from(secret, 'utf8'))}`
}

export function open(sealed: string): string {
  const [v, wrapped, data] = sealed.split('.')
  if (v !== 'env1') throw new Error('unknown envelope')
  for (const k of [kek(), kek('BYOK_KEK_OLD')]) {
    if (!k) continue
    try {
      return ungcm(ungcm(k, wrapped), data).toString('utf8')
    } catch {}
  }
  throw new Error('cannot unwrap key')
}

export const mask = (s: string) => (s.length <= 8 ? '••••' : `${s.slice(0, 4)}••••${s.slice(-4)}`)
