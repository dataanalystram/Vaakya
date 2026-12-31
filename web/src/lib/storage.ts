/**
 * Per-plan storage, retention, upload, export and BYOK limits — from deploy/plan_limits.json (bundled
 * as lib/plan-limits.json by scripts/sync_plan_limits.py). Storage add-ons (+100 GB each, max 4,
 * paid subscriptions only) raise the quota.
 */
import type { Payload } from 'payload'
import limitsFile from './plan-limits.json'

export interface PlanLimits {
  minutes: number
  storageGb: number
  retentionDays: number
  maxFileGb: number
  maxHeight: number
  maxFps: number
  /** Server-side export minutes per period (always ≤ 1080p30). */
  cloudExportMinutes: number
  /** e.g. mp4_h264, mp4_hevc, mov_h264, webm_vp9, m4a_aac, wav, mp3, srt, vtt, ass, txt, json_words */
  exportFormats: string[] | null
  bitratePresets: string[] | null
  mcpAccess: 'none' | 'read' | 'full'
  byokEnabled: boolean
  byokConsumesPoolMinutes: boolean
  byokFairUseMin: number
  devices: number
  /** Brand fonts a user may upload. */
  customFonts: number
}

export const CLOUD_EXPORT_MAX = { height: 1080, fps: 30 }
export const GB = 1024 ** 3

export function fromPricingFile(p: Record<string, any>): PlanLimits {
  const res = typeof p.max_resolution === 'string' ? parseInt(p.max_resolution, 10) : Number(p.max_resolution ?? 1080)
  const ef = p.export_formats as Record<string, string[]> | undefined
  return {
    minutes: Number(p.minutes ?? 0),
    storageGb: Number(p.storage_gb ?? 0),
    retentionDays: Number(p.retention_days ?? 3),
    maxFileGb: Number(p.max_upload_gb ?? 1),
    maxHeight: Number.isFinite(res) && res > 0 ? res : 1080,
    maxFps: Number(p.fps ?? 30),
    cloudExportMinutes: Number(p.cloud_export_min_1080p30 ?? 0),
    exportFormats: ef ? [...(ef.video ?? []), ...(ef.captions ?? []), ...(ef.audio ?? []), ...(ef.alpha ?? [])] : null,
    bitratePresets: p.bitrate_presets ?? null,
    mcpAccess: p.mcp_access ?? 'full',
    byokEnabled: p.byok_enabled ?? false,
    byokConsumesPoolMinutes: p.byok_consumes_pool_minutes ?? false,
    byokFairUseMin: Number(p.byok_fair_use_min ?? 0),
    devices: Number(p.devices ?? 2),
    customFonts: Number(p.custom_fonts ?? 0),
  }
}

export const PLAN_LIMITS: Record<string, PlanLimits> = Object.fromEntries((limitsFile.plans as Record<string, any>[]).map((p) => [p.id, fromPricingFile(p)]))
export const PRICING_VERSION = String(limitsFile.version)

export async function limitsFor(payload: Payload, userId: string | number) {
  const u = await payload.findByID({ collection: 'users', id: userId, depth: 1, overrideAccess: true })
  const plan = u.plan as { slug?: string } | null
  const active = !u.planExpiresAt || new Date(u.planExpiresAt as string).getTime() > Date.now()
  const slug = (active && plan?.slug && PLAN_LIMITS[plan.slug] && plan.slug) || 'free'
  return { slug, limits: PLAN_LIMITS[slug] ?? PLAN_LIMITS.free, source: `deploy/plan_limits.json@${PRICING_VERSION}` }
}

/** Active storage add-ons (+100 GB each, max 4). */
export async function storageAddons(payload: Payload, userId: string | number) {
  const r = await payload.find({
    collection: 'subscriptions',
    where: { and: [{ user: { equals: userId } }, { status: { equals: 'active' } }, { periodEnd: { greater_than: new Date().toISOString() } }] },
    depth: 1,
    limit: 50,
    overrideAccess: true,
  })
  const n = r.docs.filter((s) => (s.plan as { kind?: string } | null)?.kind === 'addon').length
  return Math.min(n, 4)
}

/** Bytes stored by the user: completed + in-flight uploads (in-flight counted at full size). */
export async function storageUsed(payload: Payload, userId: string | number) {
  let bytes = 0
  let page = 1
  for (;;) {
    const r = await payload.find({
      collection: 'uploads',
      where: { and: [{ user: { equals: userId } }, { status: { in: ['uploading', 'complete'] } }] },
      limit: 500,
      page,
      depth: 0,
      overrideAccess: true,
    })
    for (const d of r.docs) bytes += Number(d.size) || 0
    if (!r.hasNextPage) break
    page++
  }
  return bytes
}

export async function storageSummary(payload: Payload, userId: string | number) {
  const { slug, limits } = await limitsFor(payload, userId)
  const addons = slug === 'free' ? 0 : await storageAddons(payload, userId)
  const used = await storageUsed(payload, userId)
  return {
    plan: slug,
    usedBytes: used,
    quotaBytes: (limits.storageGb + addons * 100) * GB,
    addons,
    retentionDays: limits.retentionDays,
    maxFileBytes: limits.maxFileGb * GB,
  }
}
