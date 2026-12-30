/** Small crypto helpers shared by the auth modules (node:crypto — available on Workers with nodejs_compat). */
import crypto from 'node:crypto'

export const randomToken = (bytes = 32) => crypto.randomBytes(bytes).toString('base64url')
export const sha256 = (s: string) => crypto.createHash('sha256').update(s).digest('hex')

/** Keyed hash (for OTP codes, rate-limit keys, device ids): never store the raw value. */
export function keyedHash(purpose: string, value: string) {
  const secret = process.env.PAYLOAD_SECRET || 'dev-secret'
  return crypto.createHmac('sha256', `${secret}:${purpose}`).update(value).digest('hex')
}

export function safeEqual(a: string, b: string) {
  const x = Buffer.from(a)
  const y = Buffer.from(b)
  return x.length === y.length && crypto.timingSafeEqual(x, y)
}

/** Uniform random integer in [0, max) without modulo bias. */
export const randomInt = (max: number) => crypto.randomInt(max)

export function numericCode(digits = 6) {
  let s = ''
  for (let i = 0; i < digits; i++) s += String(crypto.randomInt(10))
  return s
}

// ---- AES-256-GCM for secrets at rest (TOTP seeds). Key derived from PAYLOAD_SECRET. ----
function aesKey() {
  return crypto.createHash('sha256').update(`vaakya-at-rest:${process.env.PAYLOAD_SECRET || 'dev-secret'}`).digest()
}
export function encrypt(plain: string) {
  const iv = crypto.randomBytes(12)
  const c = crypto.createCipheriv('aes-256-gcm', aesKey(), iv)
  const body = Buffer.concat([c.update(plain, 'utf8'), c.final()])
  return ['v1', iv.toString('base64url'), body.toString('base64url'), c.getAuthTag().toString('base64url')].join('.')
}
export function decrypt(box: string) {
  const [v, iv, body, tag] = box.split('.')
  if (v !== 'v1') throw new Error('bad box')
  const d = crypto.createDecipheriv('aes-256-gcm', aesKey(), Buffer.from(iv, 'base64url'))
  d.setAuthTag(Buffer.from(tag, 'base64url'))
  return Buffer.concat([d.update(Buffer.from(body, 'base64url')), d.final()]).toString('utf8')
}

// ---- RFC 4648 base32 + RFC 6238 TOTP (SHA-1, 30 s, 6 digits — what authenticator apps expect) ----
const B32 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567'
export function base32Encode(buf: Buffer) {
  let bits = 0
  let value = 0
  let out = ''
  for (const byte of buf) {
    value = (value << 8) | byte
    bits += 8
    while (bits >= 5) {
      out += B32[(value >>> (bits - 5)) & 31]
      bits -= 5
    }
  }
  if (bits > 0) out += B32[(value << (5 - bits)) & 31]
  return out
}
export function base32Decode(s: string) {
  const clean = s.replace(/=+$/, '').replace(/\s/g, '').toUpperCase()
  let bits = 0
  let value = 0
  const out: number[] = []
  for (const ch of clean) {
    const i = B32.indexOf(ch)
    if (i < 0) throw new Error('bad base32')
    value = (value << 5) | i
    bits += 5
    if (bits >= 8) {
      out.push((value >>> (bits - 8)) & 255)
      bits -= 8
    }
  }
  return Buffer.from(out)
}
export function hotp(secret: Buffer, counter: number, digits = 6) {
  const msg = Buffer.alloc(8)
  msg.writeBigUInt64BE(BigInt(counter))
  const h = crypto.createHmac('sha1', secret).update(msg).digest()
  const off = h[h.length - 1] & 0xf
  const bin = ((h[off] & 0x7f) << 24) | (h[off + 1] << 16) | (h[off + 2] << 8) | h[off + 3]
  return String(bin % 10 ** digits).padStart(digits, '0')
}
export function totp(secretB32: string, at = Date.now(), step = 30, digits = 6) {
  return hotp(base32Decode(secretB32), Math.floor(at / 1000 / step), digits)
}
/** Accept the current step ±1 (clock drift). Returns the matched counter or null. */
export function verifyTotp(secretB32: string, code: string, at = Date.now()) {
  if (!/^\d{6}$/.test(code)) return null
  const c = Math.floor(at / 1000 / 30)
  for (const d of [0, -1, 1]) if (safeEqual(hotp(base32Decode(secretB32), c + d), code)) return c + d
  return null
}
