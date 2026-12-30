/**
 * Plan table. Source of truth: deploy/plan_limits.json (pricing model, final 2026-12-23), embedded here
 * as `plan-limits.json` (copied by scripts/sync_plan_limits.py) so it also works on Workers (no fs).
 * One minute pool for captions + Auto Trim; prices GST-inclusive (stored in paise); app prices cover
 * store fees. Cloud export is capped at 1080p30 (4K/60 fps render on device).
 */
import limits from './plan-limits.json'

type Src = Record<string, any>

const KIND: Record<string, string> = { free: 'free', pass: 'pass', sub: 'subscription', subscription: 'subscription', topup: 'topup', addon: 'addon' }
const TAGLINE: Record<string, string> = {
  free: 'Try everything, every month',
  starter: 'One week to see if it clicks',
  week: 'For a busy shoot week',
  creator: 'Daily reels and shorts',
  pro: 'Long-form, podcasts and 4K',
  studio: 'Teams and agencies',
  topup: '+120 minutes that never expire',
  storage100: '+100 GB cloud storage',
}

/** Slugs kept stable for existing payments (old seed used `topup-120`). */
const SLUG: Record<string, string> = { topup: 'topup-120' }

export function toPlan(p: Src, sort: number) {
  const res = typeof p.max_resolution === 'string' ? parseInt(p.max_resolution, 10) : 1080
  const ef = p.export_formats as Record<string, string[]> | undefined
  return {
    slug: SLUG[p.id] ?? p.id,
    name: p.name,
    tagline: TAGLINE[p.id] ?? '',
    kind: KIND[p.kind] ?? p.kind,
    priceInrPaise: Math.round(Number(p.price_inr?.web ?? 0) * 100),
    priceAppInrPaise: Math.round(Number(p.price_inr?.app ?? 0) * 100),
    priceYearlyInrPaise: p.price_inr_yearly ? Math.round(p.price_inr_yearly.web * 100) : null,
    priceYearlyAppInrPaise: p.price_inr_yearly ? Math.round(p.price_inr_yearly.app * 100) : null,
    priceUsdCents: null,
    periodDays: p.never_expires ? null : (p.period_days ?? (p.kind === 'free' ? 30 : p.kind === 'addon' ? 30 : null)),
    minutes: Number(p.minutes ?? 0),
    maxHeight: Number.isFinite(res) ? res : 1080,
    maxFps: Number(p.fps ?? 30),
    watermark: Boolean(p.watermark),
    subtitleExport: true,
    customFonts: Number(p.custom_fonts ?? 0),
    devices: Number(p.devices ?? 0),
    oncePerAccount: Boolean(p.once_per_account),
    storageGb: Number(p.storage_gb ?? 0),
    retentionDays: Number(p.retention_days ?? 7),
    maxUploadGb: Number(p.max_upload_gb ?? 0),
    cloudExportMinutes: Number(p.cloud_export_min_1080p30 ?? 0),
    byokFairUseMinutes: Number(p.byok_fair_use_min ?? 0),
    stackableMax: p.stackable_max ?? null,
    mcpAccess: p.mcp_access ?? (p.kind === 'free' ? 'read' : 'full'),
    exportFormats: ef ? [...(ef.video ?? []), ...(ef.captions ?? []), ...(ef.audio ?? []), ...(ef.alpha ?? [])] : null,
    highlight: p.id === 'creator',
    sort,
    active: true,
  }
}

export const PLAN_SEED = (limits.plans as Src[]).map(toPlan)
export type PlanSeed = (typeof PLAN_SEED)[number]

export async function seedPlans(payload: import('payload').Payload) {
  for (const p of PLAN_SEED) {
    const found = await payload.find({ collection: 'plans', where: { slug: { equals: p.slug } }, limit: 1, overrideAccess: true })
    if (found.docs.length) {
      await payload.update({ collection: 'plans', id: found.docs[0].id, data: { ...p } as never, overrideAccess: true })
      continue
    }
    await payload.create({ collection: 'plans', data: { ...p } as never, overrideAccess: true })
  }
  // retire plans no longer in the table
  const all = await payload.find({ collection: 'plans', limit: 100, overrideAccess: true })
  for (const d of all.docs) {
    if (!PLAN_SEED.some((p) => p.slug === d.slug) && d.active !== false)
      await payload.update({ collection: 'plans', id: d.id, data: { active: false } as never, overrideAccess: true })
  }
}
