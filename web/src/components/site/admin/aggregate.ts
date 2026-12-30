/** Pure aggregation of site-events for the admin dashboard (unit-tested). */
export type Ev = { type: string; path: string; label?: string | null; sid: string; referrerHost?: string | null; device?: string | null; createdAt: string }

export type SiteStats = {
  days: { day: string; views: number; sessions: number }[]
  totals: { views: number; sessions: number; ctaClicks: number; signupStarts: number; signupCompletes: number }
  funnel: { step: string; sessions: number }[]
  topPages: { key: string; n: number }[]
  topCtas: { key: string; n: number }[]
  referrers: { key: string; n: number }[]
  devices: { key: string; n: number }[]
}

const top = (m: Map<string, number>, n = 10) => [...m.entries()].sort((a, b) => b[1] - a[1]).slice(0, n).map(([key, v]) => ({ key, n: v }))
const inc = (m: Map<string, number>, k: string) => m.set(k, (m.get(k) ?? 0) + 1)

export function aggregate(events: Ev[], daysBack: number, now = new Date()): SiteStats {
  const dayKeys: string[] = []
  for (let i = daysBack - 1; i >= 0; i--) dayKeys.push(new Date(now.getTime() - i * 86400_000).toISOString().slice(0, 10))
  const perDay = new Map(dayKeys.map((d) => [d, { views: 0, sids: new Set<string>() }]))
  const pages = new Map<string, number>()
  const ctas = new Map<string, number>()
  const refs = new Map<string, number>()
  const devs = new Map<string, number>()
  const stage = { viewed: new Set<string>(), cta: new Set<string>(), start: new Set<string>(), done: new Set<string>() }
  let views = 0,
    ctaClicks = 0,
    starts = 0,
    completes = 0
  const allSids = new Set<string>()
  for (const e of events) {
    allSids.add(e.sid)
    const d = perDay.get(e.createdAt.slice(0, 10))
    if (e.type === 'pageview') {
      views++
      stage.viewed.add(e.sid)
      inc(pages, e.path)
      if (e.referrerHost) inc(refs, e.referrerHost)
      if (e.device) inc(devs, e.device)
      if (d) {
        d.views++
        d.sids.add(e.sid)
      }
    } else if (e.type === 'cta_click') {
      ctaClicks++
      stage.cta.add(e.sid)
      inc(ctas, e.label || '(unlabelled)')
    } else if (e.type === 'signup_start') {
      starts++
      stage.start.add(e.sid)
    } else if (e.type === 'signup_complete') {
      completes++
      stage.done.add(e.sid)
    }
  }
  return {
    days: dayKeys.map((day) => ({ day, views: perDay.get(day)!.views, sessions: perDay.get(day)!.sids.size })),
    totals: { views, sessions: allSids.size, ctaClicks, signupStarts: starts, signupCompletes: completes },
    funnel: [
      { step: 'Visited', sessions: stage.viewed.size },
      { step: 'Clicked a CTA', sessions: stage.cta.size },
      { step: 'Started sign-up', sessions: stage.start.size },
      { step: 'Completed sign-up', sessions: stage.done.size },
    ],
    topPages: top(pages),
    topCtas: top(ctas),
    referrers: top(refs),
    devices: top(devs, 3),
  }
}
