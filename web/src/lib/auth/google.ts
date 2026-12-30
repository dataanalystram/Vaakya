/**
 * "Sign in with Google" — OpenID Connect authorization-code flow with PKCE (S256), state and nonce.
 * Env: GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET, optional GOOGLE_ISSUER (tests point it at a mock
 * provider), APP_URL (redirect URI = APP_URL/api/auth/google/callback).
 * ID tokens are verified with jose against the provider JWKS: signature, iss, aud, exp/iat, nonce,
 * and email_verified must be true before we trust the email for sign-in or account linking.
 */
import { createRemoteJWKSet, jwtVerify, type JWTPayload } from 'jose'
import crypto from 'node:crypto'
import { decrypt, encrypt, randomToken } from './crypto'

export const OAUTH_COOKIE = 'vaakya_oauth'
const FLOW_TTL_MS = 10 * 60_000

export const googleEnabled = () => Boolean(process.env.GOOGLE_CLIENT_ID && process.env.GOOGLE_CLIENT_SECRET)
const issuer = () => (process.env.GOOGLE_ISSUER || 'https://accounts.google.com').replace(/\/$/, '')
export const redirectUri = () => `${(process.env.APP_URL || 'http://localhost:3000').replace(/\/$/, '')}/api/auth/google/callback`

interface Discovery {
  issuer: string
  authorization_endpoint: string
  token_endpoint: string
  jwks_uri: string
}
const cache: { iss?: string; d?: Discovery; at?: number; jwks?: ReturnType<typeof createRemoteJWKSet> } = {}

export async function discovery(): Promise<Discovery> {
  const iss = issuer()
  if (cache.d && cache.iss === iss && Date.now() - (cache.at ?? 0) < 3600_000) return cache.d
  const r = await fetch(`${iss}/.well-known/openid-configuration`)
  if (!r.ok) throw new Error(`OIDC discovery failed: ${r.status}`)
  const d = (await r.json()) as Discovery
  Object.assign(cache, { iss, d, at: Date.now(), jwks: createRemoteJWKSet(new URL(d.jwks_uri)) })
  return d
}

/** Only same-site relative paths are allowed as the post-login destination. */
export function safeNext(next: string | null | undefined, fallback = '/dashboard') {
  if (!next || !next.startsWith('/') || next.startsWith('//') || next.startsWith('/\\') || next.length > 300) return fallback
  return next
}

export async function startUrl(next?: string | null) {
  const d = await discovery()
  const state = randomToken(24)
  const nonce = randomToken(24)
  const verifier = randomToken(48)
  const challenge = crypto.createHash('sha256').update(verifier).digest('base64url')
  const flow = encrypt(JSON.stringify({ state, nonce, verifier, next: safeNext(next), exp: Date.now() + FLOW_TTL_MS }))
  const u = new URL(d.authorization_endpoint)
  u.search = new URLSearchParams({
    response_type: 'code',
    client_id: process.env.GOOGLE_CLIENT_ID!,
    redirect_uri: redirectUri(),
    scope: 'openid email profile',
    state,
    nonce,
    code_challenge: challenge,
    code_challenge_method: 'S256',
    prompt: 'select_account',
  }).toString()
  const secure = (process.env.APP_URL || '').startsWith('https://')
  const cookie = `${OAUTH_COOKIE}=${flow}; Path=/api/auth/google; HttpOnly; SameSite=Lax; Max-Age=${FLOW_TTL_MS / 1000}${secure ? '; Secure' : ''}`
  return { url: u.toString(), cookie }
}

export const clearFlowCookie = () => `${OAUTH_COOKIE}=; Path=/api/auth/google; HttpOnly; SameSite=Lax; Max-Age=0`

export interface GoogleIdentity {
  sub: string
  email: string
  name?: string
  next: string
}

export class OidcError extends Error {}

export async function finish(params: URLSearchParams, flowCookie: string | null): Promise<GoogleIdentity> {
  if (params.get('error')) throw new OidcError(`provider error: ${params.get('error')}`)
  if (!flowCookie) throw new OidcError('missing flow cookie')
  let flow: { state: string; nonce: string; verifier: string; next: string; exp: number }
  try {
    flow = JSON.parse(decrypt(flowCookie))
  } catch {
    throw new OidcError('bad flow cookie')
  }
  if (Date.now() > flow.exp) throw new OidcError('sign-in took too long')
  const state = params.get('state') || ''
  if (!state || state !== flow.state) throw new OidcError('state mismatch')
  const code = params.get('code')
  if (!code) throw new OidcError('missing code')
  const d = await discovery()
  const tr = await fetch(d.token_endpoint, {
    method: 'POST',
    headers: { 'content-type': 'application/x-www-form-urlencoded' },
    body: new URLSearchParams({
      grant_type: 'authorization_code',
      code,
      redirect_uri: redirectUri(),
      client_id: process.env.GOOGLE_CLIENT_ID!,
      client_secret: process.env.GOOGLE_CLIENT_SECRET!,
      code_verifier: flow.verifier,
    }),
  })
  if (!tr.ok) throw new OidcError(`token exchange failed: ${tr.status}`)
  const tokens = (await tr.json()) as { id_token?: string }
  if (!tokens.id_token) throw new OidcError('no id_token')
  const iss = d.issuer
  const issuers = iss === 'https://accounts.google.com' ? [iss, 'accounts.google.com'] : [iss]
  let claims: JWTPayload & { email?: string; email_verified?: boolean | string; nonce?: string; name?: string }
  try {
    const v = await jwtVerify(tokens.id_token, cache.jwks!, { issuer: issuers, audience: process.env.GOOGLE_CLIENT_ID!, clockTolerance: 60 })
    claims = v.payload as typeof claims
  } catch (e) {
    throw new OidcError(`id_token rejected: ${(e as Error).message}`)
  }
  if (claims.nonce !== flow.nonce) throw new OidcError('nonce mismatch')
  if (!claims.sub || !claims.email) throw new OidcError('missing sub/email')
  if (!(claims.email_verified === true || claims.email_verified === 'true')) throw new OidcError('Google email is not verified')
  return { sub: claims.sub, email: claims.email.toLowerCase(), name: claims.name, next: flow.next }
}
