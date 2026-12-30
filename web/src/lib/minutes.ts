/**
 * One shared minutes pool for captions and Auto Trim (user requirement R1: minutes, not credits).
 * Ledger rows: grants (+seconds, optional expiry) and usage (−seconds). Balance is computed FIFO:
 * each usage row consumes the earliest-expiring grant that was valid at that moment; at query time
 * only unexpired grant remainders count. Everything is idempotent by `idempotencyKey`.
 */
import type { Payload, Where } from 'payload'
import type { EngineUsage } from './engine'
import limitsFile from './plan-limits.json'

export interface LedgerRow {
  deltaSeconds: number
  reason: string
  createdAt: string
  expiresAt?: string | null
}

export interface MinutesSummary {
  /** Seconds left right now. */
  seconds: number
  /** Whole minutes left (floor). */
  minutes: number
  /** Seconds granted in grants still valid (for "x of y" meters). */
  grantedSeconds: number
  usedSeconds: number
  /** Earliest expiry among grants that still have minutes. */
  nextExpiry: string | null
}

/** Pure FIFO evaluation (unit-tested). */
export function evaluate(rows: LedgerRow[], now = new Date()): MinutesSummary {
  const sorted = [...rows].sort((a, b) => a.createdAt.localeCompare(b.createdAt))
  type Bucket = { left: number; total: number; exp: number }
  const buckets: Bucket[] = []
  let debt = 0
  for (const r of sorted) {
    const t = new Date(r.createdAt).getTime()
    if (r.deltaSeconds > 0) {
      const b = { left: r.deltaSeconds, total: r.deltaSeconds, exp: r.expiresAt ? new Date(r.expiresAt).getTime() : Infinity }
      // pay off usage recorded while the balance was empty (should not happen, engine checks quota first)
      const pay = Math.min(debt, b.left)
      b.left -= pay
      debt -= pay
      buckets.push(b)
    } else {
      let need = -r.deltaSeconds
      const live = buckets.filter((b) => b.left > 0 && b.exp > t).sort((a, b) => a.exp - b.exp)
      for (const b of live) {
        const take = Math.min(need, b.left)
        b.left -= take
        need -= take
        if (need <= 0) break
      }
      debt += need
    }
  }
  const nowMs = now.getTime()
  const valid = buckets.filter((b) => b.exp > nowMs)
  const seconds = Math.max(0, valid.reduce((s, b) => s + b.left, 0) - debt)
  const grantedSeconds = valid.reduce((s, b) => s + b.total, 0)
  const withLeft = valid.filter((b) => b.left > 0 && Number.isFinite(b.exp)).sort((a, b) => a.exp - b.exp)
  return {
    seconds,
    minutes: Math.floor(seconds / 60),
    grantedSeconds,
    usedSeconds: Math.max(0, grantedSeconds - seconds),
    nextExpiry: withLeft[0] ? new Date(withLeft[0].exp).toISOString() : null,
  }
}

export type Pool = 'minutes' | 'cloud-export' | 'byok'

export async function ledgerRows(payload: Payload, userId: string | number, pool: Pool = 'minutes'): Promise<LedgerRow[]> {
  const out: LedgerRow[] = []
  let page = 1
  const poolWhere: Where = pool === 'minutes' ? { or: [{ pool: { equals: 'minutes' } }, { pool: { exists: false } }] } : { pool: { equals: pool } }
  for (;;) {
    const r = await payload.find({
      collection: 'usage-ledger',
      where: { and: [{ user: { equals: userId } }, poolWhere] },
      limit: 500,
      page,
      depth: 0,
      sort: 'createdAt',
      overrideAccess: true,
    })
    for (const d of r.docs)
      out.push({ deltaSeconds: Number(d.deltaSeconds), reason: String(d.reason), createdAt: String(d.createdAt), expiresAt: (d.expiresAt as string) ?? null })
    if (!r.hasNextPage) break
    page++
  }
  return out
}

export async function minutesLeft(payload: Payload, userId: string | number, now = new Date()) {
  return evaluate(await ledgerRows(payload, userId, 'minutes'), now)
}

/** Cloud-export pool (server renders, ≤1080p30) or the BYOK fair-use meter. */
export async function poolLeft(payload: Payload, userId: string | number, pool: Pool, now = new Date()) {
  return evaluate(await ledgerRows(payload, userId, pool), now)
}

async function insertOnce(payload: Payload, data: Record<string, unknown>): Promise<boolean> {
  const existing = await payload.find({
    collection: 'usage-ledger',
    where: { idempotencyKey: { equals: data.idempotencyKey as string } },
    limit: 1,
    depth: 0,
    overrideAccess: true,
  })
  if (existing.docs.length) return false
  try {
    await payload.create({ collection: 'usage-ledger', data: data as never, overrideAccess: true })
    return true
  } catch (e) {
    if (String(e).toLowerCase().includes('unique')) return false
    throw e
  }
}

/** Grant a plan's minutes once per `ref` (payment event, monthly free key …). */
export async function grantMinutes(
  payload: Payload,
  userId: string | number,
  minutes: number,
  ref: string,
  opts: { expiresAt?: Date; source?: string; note?: string; reason?: 'grant' | 'topup'; pool?: Pool } = {},
) {
  if (minutes <= 0) return false
  const pool = opts.pool ?? 'minutes'
  return insertOnce(payload, {
    user: userId,
    pool,
    deltaSeconds: Math.round(minutes * 60),
    reason: opts.reason ?? 'grant',
    source: opts.source ?? 'plan',
    idempotencyKey: pool === 'minutes' ? `grant:${ref}` : `grant:${pool}:${ref}`,
    expiresAt: opts.expiresAt?.toISOString(),
    note: opts.note,
  })
}

export async function grantPlan(
  payload: Payload,
  userId: string | number,
  plan: { slug: string; kind?: string; minutes: number; cloudExportMinutes?: number | null; byokFairUseMinutes?: number | null },
  ref: string,
  expiresAt?: Date,
) {
  const topup = plan.kind === 'topup'
  if (plan.cloudExportMinutes) await grantMinutes(payload, userId, plan.cloudExportMinutes, ref, { expiresAt, source: 'plan', pool: 'cloud-export', note: `plan ${plan.slug}` })
  if (plan.byokFairUseMinutes) await grantMinutes(payload, userId, plan.byokFairUseMinutes, ref, { expiresAt, source: 'plan', pool: 'byok', note: `plan ${plan.slug}` })
  return grantMinutes(payload, userId, plan.minutes, ref, {
    // top-up minutes never expire
    expiresAt: topup ? undefined : expiresAt,
    source: topup ? 'topup' : 'plan',
    reason: topup ? 'topup' : 'grant',
    note: `plan ${plan.slug}`,
  })
}

/**
 * Debit what the engine measured for one job, once. Captions and Auto Trim of the same audio are one
 * job and are charged once (the larger of the two meters), never twice.
 */
export async function debitJob(payload: Payload, userId: string | number, usage: EngineUsage[], pool: Pool = 'minutes') {
  const byJob = new Map<string, EngineUsage[]>()
  for (const u of usage) byJob.set(u.job_id, [...(byJob.get(u.job_id) ?? []), u])
  let n = 0
  for (const [jobId, us] of byJob) {
    const billable = us.filter((u) => u.meter === 'caption_seconds' || u.meter === 'trim_seconds')
    if (!billable.length) continue
    const secs = Math.max(...billable.map((u) => Math.abs(u.billed_seconds)))
    const meters = new Set(billable.map((u) => u.meter))
    const source = meters.size === 2 ? 'captions+trim' : meters.has('trim_seconds') ? 'trim' : 'captions'
    const ok = await insertOnce(payload, {
      user: userId,
      pool,
      deltaSeconds: -secs,
      reason: 'usage',
      source: pool === 'byok' ? 'byok' : source,
      idempotencyKey: pool === 'minutes' ? `usage:${jobId}` : `usage:${pool}:${jobId}`,
      jobId,
    })
    if (ok) n++
  }
  return n
}

/** Debit one cloud export (server render) from the cloud-export pool, once per render id. */
export async function debitExport(payload: Payload, userId: string | number, renderId: string, seconds: number) {
  return insertOnce(payload, { user: userId, pool: 'cloud-export', deltaSeconds: -Math.max(1, Math.ceil(seconds)), reason: 'usage', source: 'export', idempotencyKey: `usage:cloud-export:${renderId}`, jobId: renderId })
}

/** Calendar-month window (UTC) for the free plan's monthly minutes. */
export function monthWindow(now = new Date()) {
  const start = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), 1))
  const end = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth() + 1, 1))
  const key = `${start.getUTCFullYear()}-${String(start.getUTCMonth() + 1).padStart(2, '0')}`
  return { start, end, key }
}

const FREE = (limitsFile.plans as { id: string; minutes: number; byok_fair_use_min?: number; cloud_export_min_1080p30?: number }[]).find((p) => p.id === 'free')!
export const FREE_MONTHLY_MINUTES = FREE.minutes

/** Give a verified account its free monthly minutes (once per month, unless the trial is blocked). */
export async function ensureFreeMinutes(payload: Payload, user: { id: string | number; trialBlocked?: boolean | null }, now = new Date()) {
  const { end, key } = monthWindow(now)
  // BYOK fair-use is not a trial benefit (users bring their own key), so it is granted even when the trial is withheld
  if (FREE.byok_fair_use_min) await grantMinutes(payload, user.id, FREE.byok_fair_use_min, `free:${user.id}:${key}`, { expiresAt: end, source: 'free-monthly', pool: 'byok' })
  if (FREE.cloud_export_min_1080p30) await grantMinutes(payload, user.id, FREE.cloud_export_min_1080p30, `free:${user.id}:${key}`, { expiresAt: end, source: 'free-monthly', pool: 'cloud-export' })
  if (user.trialBlocked) return false
  return grantMinutes(payload, user.id, FREE_MONTHLY_MINUTES, `free:${user.id}:${key}`, {
    expiresAt: end,
    source: 'free-monthly',
    note: `free minutes ${key}`,
  })
}

/**
 * Yearly subscriptions get their monthly allowance month by month (lazily, on use): one grant per
 * 30-day slice of the subscription, idempotent by `sub:<id>:<slice>`.
 */
export async function ensureSubscriptionSlices(payload: Payload, userId: string | number, now = new Date()) {
  const subs = await payload.find({
    collection: 'subscriptions',
    where: { and: [{ user: { equals: userId } }, { status: { equals: 'active' } }, { billing: { equals: 'yearly' } }] },
    depth: 1,
    limit: 10,
    overrideAccess: true,
  })
  let n = 0
  for (const s of subs.docs) {
    const plan = s.plan as { slug: string; kind?: string; minutes: number; cloudExportMinutes?: number; byokFairUseMinutes?: number } | null
    if (!plan) continue
    const start = new Date(s.periodStart as string).getTime()
    if (s.periodEnd && new Date(s.periodEnd as string).getTime() < now.getTime()) continue
    const slice = Math.floor((now.getTime() - start) / (30 * 86400_000))
    if (slice < 0 || slice > 12) continue
    const end = new Date(start + (slice + 1) * 30 * 86400_000)
    if (await grantPlan(payload, userId, plan, `sub:${s.id}:${slice}`, end)) n++
  }
  return n
}
