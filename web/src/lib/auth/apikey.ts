/**
 * Personal API keys (`Authorization: Bearer vk_<prefix>_<secret>`) for the MCP server and scripts.
 * Only SHA-256(secret) is stored. Free plan keys are read-only (pricing: mcp_access=read).
 */
import type { AuthStrategy } from 'payload'
import { safeEqual, sha256 } from './crypto'
import { PLAN_LIMITS } from '../storage'

export const apiKeyStrategy: AuthStrategy = {
  name: 'vaakya-api-key',
  authenticate: async ({ headers, payload }) => {
    const m = /^Bearer\s+vk_([a-f0-9]{12})_([A-Za-z0-9_-]{20,64})$/.exec(headers.get('authorization') ?? '')
    if (!m) return { user: null }
    const r = await payload.find({ collection: 'api-keys', where: { prefix: { equals: m[1] } }, limit: 1, depth: 0, overrideAccess: true })
    const k = r.docs[0]
    if (!k || k.revokedAt || !safeEqual(sha256(m[2]), String(k.secretHash))) return { user: null }
    const userId = typeof k.user === 'object' ? (k.user as { id: string | number }).id : (k.user as string | number)
    const user = await payload.findByID({ collection: 'users', id: userId, depth: 1, overrideAccess: true }).catch(() => null)
    if (!user || user.accountStatus !== 'active') return { user: null }
    const slug = (user.plan as { slug?: string } | null)?.slug ?? 'free'
    const active = !user.planExpiresAt || new Date(user.planExpiresAt as string).getTime() > Date.now()
    const access = PLAN_LIMITS[active ? slug : 'free']?.mcpAccess ?? 'read'
    if (access === 'none') return { user: null }
    if (!k.lastUsedAt || Date.now() - new Date(k.lastUsedAt as string).getTime() > 5 * 60_000)
      await payload.update({ collection: 'api-keys', id: k.id, overrideAccess: true, data: { lastUsedAt: new Date().toISOString() } })
    return { user: { ...user, plan: (user.plan as { id?: unknown } | null)?.id ?? user.plan, collection: 'users', _strategy: 'vaakya-api-key', _readOnly: access === 'read' } as never }
  },
}
