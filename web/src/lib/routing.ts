/**
 * "Language & AI" routing profile — per language × task, which engine runs: the built-in one
 * (uses pool minutes) or one of the user's own providers (BYOK).
 *
 * Stored as JSON on users.routingProfile in exactly the shape the engine reads
 * (engine/crates/vaakya-providers/src/routing.rs `RoutingProfile`):
 *   { version: 1, rules: [{ language: 'ta' | 'indic' | 'world' | '*', task, chain: Target[] }] }
 *   Target = { type: 'builtin', engine } | { type: 'byok', provider, model? }
 * Only the user's overrides are stored; built-in defaults apply underneath, so "Built-in" in the UI
 * means "no rule". Matching order (same as the engine): rule for the language → its group
 * (indic / world) → '*' → built-in defaults.
 */
import type { Payload } from 'payload'
import { providerById } from './byok/providers'
import { LANGUAGES, isIndic } from './languages'

export const TASKS = ['transcribe', 'transliterate_roman', 'translate'] as const
export type Task = (typeof TASKS)[number]
export const BUILTIN_ENGINES = ['indic_conformer', 'whisper', 'apex', 'vaakya_translit'] as const
export type Target = { type: 'builtin'; engine: (typeof BUILTIN_ENGINES)[number] } | { type: 'byok'; provider: string; model?: string }
export type Rule = { language: string; task: Task; chain: Target[] }
export type RoutingProfile = { version: 1; rules: Rule[] }

export const EMPTY_PROFILE: RoutingProfile = { version: 1, rules: [] }

/** Which provider kinds can serve a task (providers.ts kinds). */
export const TASK_KINDS: Record<Task, ('asr' | 'llm')[]> = {
  transcribe: ['asr'],
  transliterate_roman: ['llm'],
  translate: ['llm'],
}

/** Built-in defaults, mirrored from routing.rs default_rules() (for display only; the engine decides). */
export function builtinFor(language: string | null, task: Task): { engines: string[]; label: string } {
  const lang = language && language !== '*' ? language : null
  const indic = lang === 'indic' || (lang ? isIndic(lang) : false)
  if (task === 'transcribe') return indic ? { engines: ['indic_conformer', 'whisper'], label: 'Vaakya Indic engine' } : { engines: ['whisper'], label: 'Vaakya world engine' }
  if (task === 'transliterate_roman') {
    // Hindi uses the same native ASR + transliterator default as other Indic languages; Apex is opt-in (ASR_INDIC_SUMMARY.md §2).
    return indic ? { engines: ['vaakya_translit'], label: 'Vaakya transliterator' } : { engines: [], label: 'Not offered built-in' }
  }
  return { engines: ['whisper'], label: 'Vaakya · to English' }
}

const LANG_KEYS = new Set(['*', 'indic', 'world', ...LANGUAGES.map((l) => l.code)])

export class RoutingError extends Error {
  constructor(
    message: string,
    public status = 400,
  ) {
    super(message)
  }
}

function normTarget(t: unknown, task: Task): Target {
  const o = (t ?? {}) as Record<string, unknown>
  if (o.type === 'builtin') {
    if (!BUILTIN_ENGINES.includes(o.engine as never)) throw new RoutingError(`Unknown built-in engine “${String(o.engine)}”.`)
    return { type: 'builtin', engine: o.engine as (typeof BUILTIN_ENGINES)[number] }
  }
  if (o.type === 'byok') {
    const p = providerById(String(o.provider ?? ''))
    if (!p) throw new RoutingError(`Unknown provider “${String(o.provider)}”.`)
    if (!p.kinds.some((k) => (TASK_KINDS[task] as string[]).includes(k))) throw new RoutingError(`${p.name} can't do ${taskLabel(task).toLowerCase()}.`)
    const model = typeof o.model === 'string' && o.model.trim() ? o.model.trim().slice(0, 80) : undefined
    return model ? { type: 'byok', provider: p.id, model } : { type: 'byok', provider: p.id }
  }
  throw new RoutingError('Each choice must be built-in or one of your providers.')
}

/** Validate + normalise a whole profile (PUT). Later duplicates win, like the engine's upsert. */
export function normalizeProfile(input: unknown): RoutingProfile {
  const o = (input ?? {}) as Record<string, unknown>
  const raw = Array.isArray(o.rules) ? o.rules : []
  if (raw.length > 400) throw new RoutingError('Too many rules.')
  const out: Rule[] = []
  for (const r of raw as Record<string, unknown>[]) {
    const language = String(r?.language ?? '').toLowerCase()
    const task = String(r?.task ?? '') as Task
    if (!LANG_KEYS.has(language)) throw new RoutingError(`Unknown language “${language}”.`)
    if (!TASKS.includes(task)) throw new RoutingError(`Unknown task “${task}”.`)
    const chain = (Array.isArray(r.chain) ? r.chain : []).slice(0, 4).map((t) => normTarget(t, task))
    const i = out.findIndex((x) => x.language === language && x.task === task)
    if (i >= 0) out.splice(i, 1)
    out.push({ language, task, chain })
  }
  return { version: 1, rules: out }
}

/** Set (or with provider 'builtin' reset) one cell. */
export function setChoice(profile: RoutingProfile, language: string, task: Task, choice: string, model?: string): RoutingProfile {
  const rules = profile.rules.filter((r) => !(r.language === language && r.task === task))
  if (choice !== 'builtin') rules.push({ language, task, chain: [{ type: 'byok', provider: choice, ...(model ? { model } : {}) }] })
  return normalizeProfile({ version: 1, rules })
}

/** Rule that applies to `language` × `task` from the user's rules (null = built-in default). */
export function userRuleFor(profile: RoutingProfile, language: string | null, task: Task): { rule: Rule; matched: string } | null {
  const keys = language ? [language, isIndic(language) ? 'indic' : 'world', '*'] : ['*']
  for (const k of keys) {
    const r = [...profile.rules].reverse().find((x) => x.task === task && x.language === k)
    if (r) return { rule: r, matched: k }
  }
  return null
}

/** The BYOK provider id that will run, or null for built-in. */
export function byokProviderFor(profile: RoutingProfile, language: string | null, task: Task): string | null {
  const r = userRuleFor(profile, language, task)
  const first = r?.rule.chain[0]
  return first && first.type === 'byok' ? first.provider : null
}

export const taskLabel = (t: Task) => (t === 'transcribe' ? 'Transcribe' : t === 'transliterate_roman' ? 'Roman script' : 'Translate')

export async function routingOf(payload: Payload, userId: string | number): Promise<RoutingProfile> {
  const u = await payload.findByID({ collection: 'users', id: userId, depth: 0, overrideAccess: true })
  try {
    return normalizeProfile((u as { routingProfile?: unknown }).routingProfile ?? EMPTY_PROFILE)
  } catch {
    return EMPTY_PROFILE // a provider removed from the catalogue never breaks the app
  }
}

export async function saveRouting(payload: Payload, userId: string | number, profile: RoutingProfile) {
  await payload.update({ collection: 'users', id: userId, overrideAccess: true, data: { routingProfile: profile } as never })
  return profile
}
