import type { Payload } from 'payload'
import { providerById } from './providers'
import { open } from './vault'

/** For job routing: the user's working ASR key, if any (decrypted only in memory, server side). */
export async function userAsrProvider(req: { payload: Payload }, userId: string | number, prefer?: string | null) {
  const r = await req.payload.find({ collection: 'ai-keys', where: { and: [{ user: { equals: userId } }, { status: { in: ['ok', 'format-ok'] } }] }, limit: 20, depth: 0, overrideAccess: true, showHiddenFields: true })
  const ok = (d: (typeof r.docs)[number]) => providerById(String(d.provider))?.kinds.includes('asr')
  const row = prefer ? r.docs.find((d) => String(d.provider) === prefer && ok(d)) : r.docs.find((d) => ((d.useFor as string[]) ?? []).includes('asr') && providerById(String(d.provider))?.kinds.includes('asr'))
  if (!row) return null
  return { provider: String(row.provider), baseUrl: String(row.baseUrl ?? ''), model: (row.model as string) ?? null, key: row.sealed ? open(String(row.sealed)) : '' }
}

/** Engine ProviderSpec (vaakya-providers ProviderSpec): `kind` = catalogue id, key decrypted in memory only. */
export type EngineProviderSpec = { kind: string; name?: string; base_url: string; api_key: string; model: string | null }

/**
 * Every working key the user saved (status ok / format-ok), for the engine's routing profile to pick
 * from per language × task (transcribe, transliterate_roman, translate). The engine matches routing
 * targets by `name`, then `kind`; a second key of the same kind gets `name: <kind>#2` so it never
 * shadows the first. Keys that fail to unwrap are skipped (never sent half-broken).
 */
export async function userProviders(req: { payload: Payload }, userId: string | number): Promise<EngineProviderSpec[]> {
  const r = await req.payload.find({ collection: 'ai-keys', where: { and: [{ user: { equals: userId } }, { status: { in: ['ok', 'format-ok'] } }] }, limit: 50, depth: 0, sort: 'createdAt', overrideAccess: true, showHiddenFields: true })
  const seen = new Map<string, number>()
  const out: EngineProviderSpec[] = []
  for (const d of r.docs) {
    const p = providerById(String(d.provider))
    if (!p) continue
    let key = ''
    if (d.sealed) {
      try {
        key = open(String(d.sealed))
      } catch {
        continue
      }
    } else if (p.needsKey) continue
    const n = (seen.get(p.id) ?? 0) + 1
    seen.set(p.id, n)
    out.push({ kind: p.id, ...(n > 1 ? { name: `${p.id}#${n}` } : {}), base_url: String(d.baseUrl || p.defaultBaseUrl || ''), api_key: key, model: (d.model as string) || null })
  }
  return out
}
