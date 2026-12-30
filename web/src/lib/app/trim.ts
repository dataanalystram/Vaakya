/**
 * Auto Trim on export: the project's trimPlan (engine TrimPlan, vaakya-core/src/trim.rs) applied to the
 * multi-track timeline the engine renders. The timeline renderer has no notion of a trim plan, so the
 * web turns it into plain timeline edits:
 *   - every video/audio clip cut from the project's own source is split into the kept spans
 *     (clip in/out ∩ keep_segments), laid end to end as before;
 *   - caption words are dropped/re-timed exactly like TrimPlan::retime_words.
 * Only ACTIVE cuts count (the editor's Auto Trim toggles flip `active`). Ported 1:1 from trim.rs
 * (removed_spans / keep_segments / map_time / retime_words) — keep in sync.
 */
import type { EngineWord } from '../engine'

export type Cut = { id: number; start: number; end: number; active: boolean; words?: number[] }
export type TrimPlan = { duration: number; cuts: Cut[] }
type Span = { start: number; end: number }

/** The stored value is either the plan or an engine wrapper `{ plan, keep_segments, … }`. */
export function planOf(v: unknown): TrimPlan | null {
  const o = (v ?? null) as Record<string, any> | null
  const p = o && Array.isArray(o.cuts) ? o : o?.plan && Array.isArray(o.plan.cuts) ? o.plan : null
  if (!p || !Number.isFinite(Number(p.duration))) return null
  return { duration: Number(p.duration), cuts: p.cuts as Cut[] }
}

export function removedSpans(plan: TrimPlan): Span[] {
  const v = plan.cuts
    .filter((c) => c.active && c.end > c.start)
    .map((c) => ({ start: Math.max(c.start, 0), end: Math.min(c.end, plan.duration) }))
    .sort((a, b) => a.start - b.start)
  const out: Span[] = []
  for (const s of v) {
    const l = out[out.length - 1]
    if (l && s.start <= l.end) l.end = Math.max(l.end, s.end)
    else out.push({ ...s })
  }
  return out
}

export function keepSegments(plan: TrimPlan): Span[] {
  const keep: Span[] = []
  let t = 0
  for (const r of removedSpans(plan)) {
    if (r.start > t) keep.push({ start: t, end: r.start })
    t = r.end
  }
  if (plan.duration > t) keep.push({ start: t, end: plan.duration })
  return keep
}

export const hasActiveCuts = (plan: TrimPlan | null) => Boolean(plan && removedSpans(plan).length)

export function mapTime(plan: TrimPlan, t: number): number | null {
  let shift = 0
  for (const r of removedSpans(plan)) {
    if (t >= r.end) shift += r.end - r.start
    else if (t >= r.start) return null
    else break
  }
  return t - shift
}

export function retimeWords(plan: TrimPlan, words: EngineWord[]): EngineWord[] {
  const removed = new Set(plan.cuts.filter((c) => c.active).flatMap((c) => c.words ?? []))
  const out: EngineWord[] = []
  words.forEach((w, i) => {
    if (removed.has(i)) return
    const mid = (w.start + w.end) / 2
    if (mapTime(plan, mid) == null) return
    const s = mapTime(plan, w.start) ?? mapTime(plan, mid)!
    const e = mapTime(plan, w.end) ?? s + Math.min(w.end - w.start, 0.3)
    out.push({ ...w, start: s, end: Math.max(e, s) })
  })
  return out
}

export const outputDuration = (plan: TrimPlan) => plan.duration - removedSpans(plan).reduce((a, s) => a + s.end - s.start, 0)

/**
 * Apply the plan to a timeline (mutates a copy). `source` = the project's engine media path: only clips
 * cut from it are split (other clips are B-roll on their own time base). Returns the new timeline and
 * whether anything changed.
 */
export function applyTrimToTimeline(tl: any, plan: TrimPlan | null, source: string | null): { timeline: any; applied: boolean; outputDuration: number | null } {
  if (!plan || !hasActiveCuts(plan)) return { timeline: tl, applied: false, outputDuration: null }
  const t = structuredClone(tl)
  const keep = keepSegments(plan)
  let applied = false
  for (const tr of t.tracks ?? []) {
    if (tr.kind === 'caption' && tr.caption?.words) {
      tr.caption.words = retimeWords(plan, tr.caption.words)
      applied = true
      continue
    }
    if (tr.kind !== 'video') continue // placed audio/music/text clips are already in output time
    const clips: any[] = []
    for (const c of tr.clips ?? []) {
      if (!source || c.src !== source) {
        clips.push(c)
        continue
      }
      const a = Number(c.in ?? 0)
      const b = c.out == null ? plan.duration : Number(c.out)
      const parts = keep.map((k) => ({ start: Math.max(k.start, a), end: Math.min(k.end, b) })).filter((k) => k.end - k.start > 0.02)
      parts.forEach((k, i) => {
        const piece: any = { ...c, id: parts.length > 1 ? `${c.id ?? 'clip'}~${i}` : c.id, in: k.start, out: k.end }
        if (i > 0) {
          delete piece.transition
          piece.fade_in = 0
        }
        if (i < parts.length - 1) piece.fade_out = 0
        clips.push(piece)
      })
      applied = true
    }
    tr.clips = clips
  }
  return { timeline: t, applied, outputDuration: outputDuration(plan) }
}
