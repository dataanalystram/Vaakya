import type { Access, Where } from 'payload'

type U = { role?: string | null } | null | undefined
export const isSiteAdmin = (user: U) => user?.role === 'admin'

/** Admins: everything. Everyone else: published documents only. */
export const publishedOrAdmin: Access = ({ req }) => {
  if (isSiteAdmin(req.user as U)) return true
  return { _status: { equals: 'published' } } as Where
}
export const adminOnly: Access = ({ req }) => isSiteAdmin(req.user as U)
export const anyone: Access = () => true
