import type { Access, FieldAccess } from 'payload'

export const isAdmin: Access = ({ req }) => req.user?.role === 'admin'
export const isAdminField: FieldAccess = ({ req }) => req.user?.role === 'admin'

/** Admins see everything; users only documents where `field` equals their id. */
export const selfOrAdmin =
  (field: string): Access =>
  ({ req }) => {
    if (!req.user) return false
    if (req.user.role === 'admin') return true
    return { [field]: { equals: req.user.id } }
  }

/** API keys on plans with read-only MCP access may not write. */
export const writable = (req: { user?: unknown }) => !(req.user as { _readOnly?: boolean } | null)?._readOnly
