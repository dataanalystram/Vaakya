/** /api/me/routing — Language & AI switcher. Every change is saved immediately and used by the next job. */
import type { PayloadRequest } from 'payload'
import { readBody, reply } from '../auth/endpoints'
import { catalogue } from '../byok/providers'
import { LANGUAGES } from '../languages'
import { builtinFor, normalizeProfile, routingOf, RoutingError, saveRouting, setChoice, TASK_KINDS, TASKS, type Task } from '../routing'
import { HttpError, userOf, wrap } from './http'

async function myKeys(req: PayloadRequest, userId: string | number) {
  const r = await req.payload.find({ collection: 'ai-keys', where: { user: { equals: userId } }, limit: 50, depth: 0, overrideAccess: true })
  return r.docs.map((d) => ({ provider: String(d.provider), status: String(d.status ?? 'untested'), useFor: (d.useFor as string[]) ?? [] }))
}

const guard = <T>(fn: () => T): T => {
  try {
    return fn()
  } catch (e) {
    if (e instanceof RoutingError) throw new HttpError(e.status, e.message)
    throw e
  }
}

async function view(req: PayloadRequest, userId: string | number) {
  const [profile, keys] = await Promise.all([routingOf(req.payload, userId), myKeys(req, userId)])
  return {
    profile,
    tasks: TASKS.map((t) => ({ id: t, kinds: TASK_KINDS[t] })),
    languages: LANGUAGES,
    providers: catalogue().map((p) => ({ id: p.id, name: p.name, kinds: p.kinds, local: Boolean(p.local) })),
    keys,
    builtin: Object.fromEntries(['*', 'indic', 'world', ...LANGUAGES.map((l) => l.code)].map((code) => [code, Object.fromEntries(TASKS.map((t) => [t, builtinFor(code, t)]))])),
  }
}

export const routingEndpoints = [
  wrap('get', '/me/routing', async (req) => reply(200, await view(req, userOf(req).id))),
  /** Replace the whole profile (engine JSON shape). */
  wrap('put', '/me/routing', async (req) => {
    const u = userOf(req)
    const body = await readBody(req)
    const profile = guard(() => normalizeProfile(body))
    await saveRouting(req.payload, u.id, profile)
    return reply(200, { profile })
  }),
  /** Change one cell: {language, task, provider: 'builtin' | <provider id>, model?}. */
  wrap('patch', '/me/routing', async (req) => {
    const u = userOf(req)
    const b = await readBody(req)
    const language = String(b.language ?? '').toLowerCase()
    const task = String(b.task ?? '') as Task
    const choice = String(b.provider ?? 'builtin')
    if (choice !== 'builtin') {
      const keys = await myKeys(req, u.id)
      const k = keys.find((x) => x.provider === choice)
      if (!k) throw new HttpError(409, 'Add a key for this provider first (Settings → Use your own AI).')
      if (k.status === 'failed') throw new HttpError(409, 'That key failed its last test. Fix it under Use your own AI first.')
    }
    const cur = await routingOf(req.payload, u.id)
    const profile = guard(() => setChoice(cur, language, task, choice, typeof b.model === 'string' ? b.model : undefined))
    await saveRouting(req.payload, u.id, profile)
    return reply(200, { profile })
  }),
]

