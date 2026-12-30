/** Shared HTTP helpers for app endpoints (kept import-light to avoid module cycles). */
import type { Endpoint, PayloadRequest } from 'payload'
import { EngineError } from '../engine'
import { reply } from '../auth/endpoints'

export class HttpError extends Error {
  constructor(
    public status: number,
    message: string,
    public extra: Record<string, unknown> = {},
  ) {
    super(message)
  }
}

export function userOf(req: PayloadRequest) {
  if (!req.user) throw new HttpError(401, 'Please sign in.')
  return req.user as unknown as { id: string | number; role?: string; email?: string }
}

export const wrap = (method: Endpoint['method'], path: string, fn: (req: PayloadRequest) => Promise<Response>): Endpoint => ({
  method,
  path,
  handler: async (req) => {
    try {
      if (method !== 'get' && (req.user as { _readOnly?: boolean } | null)?._readOnly)
        throw new HttpError(403, 'This API key is read-only on the Free plan. Upgrade to edit with Claude or other MCP clients.', { upgrade: true })
      return await fn(req)
    } catch (e) {
      if (e instanceof HttpError) return reply(e.status, { error: e.message, ...e.extra })
      if (e instanceof EngineError) {
        let msg = e.message
        try {
          msg = JSON.parse(e.message.slice(e.message.indexOf('{'))).error ?? msg
        } catch {}
        return reply(e.status >= 500 ? 502 : e.status, { error: msg })
      }
      console.error('[app]', e)
      return reply(500, { error: 'Something went wrong.' })
    }
  },
})

