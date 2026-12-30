/** Editor data helpers: words → caption lines, timeline defaults and clip maths (engine Timeline JSON). */
export type Word = { text: string; start: number; end: number }
export type Clip = {
  id: string
  src?: string | null
  in?: number
  out?: number | null
  start?: number
  end?: number | null
  speed?: number
  volume?: number
  fade_in?: number
  fade_out?: number
  text?: { text: string; size?: number; color?: string; y?: number; x?: number; font?: string } | null
  label?: string
}
export type Track = { kind: 'video' | 'audio' | 'music' | 'text' | 'caption'; muted?: boolean; hidden?: boolean; clips?: Clip[]; caption?: Record<string, unknown> }
export type Timeline = { aspect: string; background: string; tracks: Track[]; ducking?: { enabled: boolean; ratio?: number } }

export const uid = () => Math.random().toString(36).slice(2, 9)

/** Group words into caption lines: break on pauses ≥ 0.6 s, sentence ends, or 7 words. */
export function toLines(words: Word[]): { start: number; end: number; idx: number[] }[] {
  const out: { start: number; end: number; idx: number[] }[] = []
  let cur: number[] = []
  words.forEach((w, i) => {
    const prev = words[i - 1]
    if (cur.length && (cur.length >= 7 || (prev && w.start - prev.end >= 0.6) || /[.!?।]$/.test(prev?.text ?? ''))) {
      out.push({ start: words[cur[0]].start, end: words[cur[cur.length - 1]].end, idx: cur })
      cur = []
    }
    cur.push(i)
  })
  if (cur.length) out.push({ start: words[cur[0]].start, end: words[cur[cur.length - 1]].end, idx: cur })
  return out
}

/** Lane order the editor shows; missing lanes are added. Caption lane words/style are server-owned. */
export function normalizeTimeline(tl: Partial<Timeline> | null | undefined, p: { aspect?: string; background?: string; videoSrc?: string | null }): Timeline {
  const t: Timeline = {
    aspect: tl?.aspect || p.aspect || '9:16',
    background: tl?.background || p.background || '#14161a',
    tracks: Array.isArray(tl?.tracks) ? (structuredClone(tl!.tracks) as Track[]) : [],
    ducking: tl?.ducking ?? { enabled: true, ratio: 0.35 },
  }
  for (const kind of ['video', 'audio', 'music', 'text', 'caption'] as const) {
    if (!t.tracks.some((x) => x.kind === kind)) t.tracks.push(kind === 'caption' ? { kind, caption: {} } : { kind, clips: [] })
  }
  const v = t.tracks.find((x) => x.kind === 'video')!
  if (!v.clips?.length && p.videoSrc) v.clips = [{ id: 'main', src: p.videoSrc, in: 0 }]
  t.tracks.sort((a, b) => ['video', 'audio', 'music', 'text', 'caption'].indexOf(a.kind) - ['video', 'audio', 'music', 'text', 'caption'].indexOf(b.kind))
  return t
}

/** Timeline length of a clip (seconds). */
export function clipLen(c: Clip, srcDur: number) {
  if (c.text) return Math.max(0.2, (c.end ?? (c.start ?? 0) + 3) - (c.start ?? 0))
  const out = c.out ?? srcDur
  return Math.max(0.05, (out - (c.in ?? 0)) / (c.speed || 1))
}

/** Video clips are laid end to end; others sit at their own start. */
export function layout(track: Track, srcDur: (c: Clip) => number) {
  let t = 0
  return (track.clips ?? []).map((c) => {
    const len = clipLen(c, srcDur(c))
    const start = track.kind === 'video' ? t : c.start ?? 0
    t = start + len
    return { clip: c, start, len }
  })
}

/** Split the clip under `at` (timeline seconds) into two. Returns the new clip list or null. */
export function splitAt(track: Track, at: number, srcDur: (c: Clip) => number): Clip[] | null {
  const lay = layout(track, srcDur)
  const hit = lay.find((l) => at > l.start + 0.05 && at < l.start + l.len - 0.05)
  if (!hit) return null
  const c = hit.clip
  const clips = [...(track.clips ?? [])]
  const i = clips.indexOf(c)
  if (c.text) {
    clips.splice(i, 1, { ...c, end: at }, { ...c, id: uid(), start: at })
    return clips
  }
  const cut = (c.in ?? 0) + (at - hit.start) * (c.speed || 1)
  const a: Clip = { ...c, out: cut, fade_out: 0 }
  const b: Clip = { ...c, id: uid(), in: cut, fade_in: 0, ...(track.kind === 'video' ? {} : { start: at }) }
  clips.splice(i, 1, a, b)
  return clips
}

export const REASON: Record<string, { label: string; cls: string }> = {
  silence: { label: 'Long pause', cls: '' },
  filler: { label: 'Filler word', cls: 'warn' },
  stutter: { label: 'Stutter', cls: 'warn' },
  repeatedtake: { label: 'Repeated take', cls: 'on' },
  repeated_take: { label: 'Repeated take', cls: 'on' },
}
