import type { AdminViewServerProps } from 'payload'
import { DefaultTemplate } from '@payloadcms/next/templates'
import { aggregate, type Ev } from './aggregate'

/* Admin → Site analytics. Server-rendered; charts are inline SVG (no chart library, nothing sent to third parties). */

function Bars({ data, label }: { data: { day: string; views: number; sessions: number }[]; label: string }) {
  const w = 720,
    h = 180,
    pad = 24
  const max = Math.max(1, ...data.map((d) => d.views))
  const bw = (w - pad * 2) / data.length
  return (
    <svg viewBox={`0 0 ${w} ${h + 28}`} role="img" aria-label={label} style={{ width: '100%', maxWidth: w, height: 'auto' }}>
      <line x1={pad} x2={w - pad} y1={h} y2={h} stroke="currentColor" strokeOpacity=".25" />
      {data.map((d, i) => {
        const bh = (d.views / max) * (h - 20)
        const sh = (d.sessions / max) * (h - 20)
        return (
          <g key={d.day}>
            <title>{`${d.day}: ${d.views} views, ${d.sessions} sessions`}</title>
            <rect x={pad + i * bw + 2} y={h - bh} width={Math.max(2, bw - 4)} height={bh} rx="2" fill="#d9480f" fillOpacity=".85" />
            <rect x={pad + i * bw + bw / 2 - 1.5} y={h - sh} width="3" height={sh} fill="#0f5c55" />
            {i % Math.ceil(data.length / 8) === 0 ? (
              <text x={pad + i * bw + bw / 2} y={h + 18} fontSize="11" textAnchor="middle" fill="currentColor" opacity=".7">
                {d.day.slice(5)}
              </text>
            ) : null}
          </g>
        )
      })}
      <text x={pad} y={12} fontSize="11" fill="currentColor" opacity=".7">
        max {max} views/day · bar = views, line = sessions
      </text>
    </svg>
  )
}

function Funnel({ steps }: { steps: { step: string; sessions: number }[] }) {
  const max = Math.max(1, steps[0]?.sessions ?? 1)
  return (
    <div role="list" aria-label="Sign-up funnel">
      {steps.map((s, i) => {
        const pct = steps[0]?.sessions ? Math.round((s.sessions / steps[0].sessions) * 1000) / 10 : 0
        return (
          <div role="listitem" key={s.step} style={{ display: 'grid', gridTemplateColumns: '160px 1fr 110px', gap: 12, alignItems: 'center', margin: '6px 0' }}>
            <span>{s.step}</span>
            <span style={{ background: 'var(--theme-elevation-100)', borderRadius: 4, height: 18, position: 'relative' }}>
              <span style={{ position: 'absolute', inset: 0, width: `${(s.sessions / max) * 100}%`, background: i === 0 ? '#0f5c55' : '#d9480f', borderRadius: 4 }} />
            </span>
            <span style={{ fontVariantNumeric: 'tabular-nums' }}>
              {s.sessions} {i > 0 ? `(${pct}%)` : ''}
            </span>
          </div>
        )
      })}
    </div>
  )
}

function Table({ title, rows }: { title: string; rows: { key: string; n: number }[] }) {
  return (
    <div>
      <h3 style={{ margin: '0 0 8px' }}>{title}</h3>
      {rows.length ? (
        <table style={{ width: '100%', borderCollapse: 'collapse' }}>
          <tbody>
            {rows.map((r) => (
              <tr key={r.key} style={{ borderTop: '1px solid var(--theme-elevation-100)' }}>
                <td style={{ padding: '6px 0', wordBreak: 'break-all' }}>{r.key}</td>
                <td style={{ padding: '6px 0', textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>{r.n}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <p style={{ opacity: 0.7 }}>No data yet.</p>
      )}
    </div>
  )
}

export async function SiteAnalyticsView(props: AdminViewServerProps) {
  const { initPageResult, params, searchParams } = props
  const req = initPageResult.req
  const user = req.user as { role?: string } | null
  const days = Math.min(90, Math.max(7, Number((searchParams as Record<string, string> | undefined)?.days) || 30))
  const body = (() => {
    if (user?.role !== 'admin') return <p>Only admins can see site analytics.</p>
    return null
  })()
  let content = body
  if (!content) {
    const since = new Date(Date.now() - days * 86400_000).toISOString()
    const res = await req.payload.find({
      collection: 'site-events' as never,
      where: { createdAt: { greater_than_equal: since } },
      limit: 50000,
      depth: 0,
      pagination: false,
      overrideAccess: true,
      select: { type: true, path: true, label: true, sid: true, referrerHost: true, device: true, createdAt: true } as never,
    })
    const s = aggregate(res.docs as unknown as Ev[], days)
    const card: React.CSSProperties = { border: '1px solid var(--theme-elevation-150)', borderRadius: 8, padding: 16 }
    content = (
      <>
        <p style={{ opacity: 0.75, maxWidth: 720 }}>
          Cookie-less, first-party events from the public site (no IP, no user id). Sessions are per browser tab. Visitors with Global Privacy Control or
          Do-Not-Track send nothing, and bots are dropped, so these are lower bounds.
        </p>
        <p>
          Range:{' '}
          {[7, 30, 90].map((d) => (
            <a key={d} href={`?days=${d}`} style={{ marginRight: 12, fontWeight: d === days ? 700 : 400 }}>
              {d} days
            </a>
          ))}
        </p>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit,minmax(150px,1fr))', gap: 12, margin: '16px 0' }}>
          {[
            ['Page views', s.totals.views],
            ['Sessions', s.totals.sessions],
            ['CTA clicks', s.totals.ctaClicks],
            ['Sign-up starts', s.totals.signupStarts],
            ['Sign-ups completed', s.totals.signupCompletes],
          ].map(([k, v]) => (
            <div key={k as string} style={card}>
              <div style={{ fontSize: 12, opacity: 0.7 }}>{k}</div>
              <div style={{ fontSize: 28, fontWeight: 700, fontVariantNumeric: 'tabular-nums' }}>{v}</div>
            </div>
          ))}
        </div>
        <div style={{ ...card, marginBottom: 16 }}>
          <h3 style={{ margin: '0 0 8px' }}>Daily traffic</h3>
          <Bars data={s.days} label={`Page views per day, last ${days} days`} />
        </div>
        <div style={{ ...card, marginBottom: 16 }}>
          <h3 style={{ margin: '0 0 8px' }}>Sign-up funnel (sessions)</h3>
          <Funnel steps={s.funnel} />
          <p style={{ fontSize: 12, opacity: 0.7 }}>&ldquo;Completed&rdquo; needs the app to POST {'{type:"signup_complete"}'} to /api/site-events/track after account creation.</p>
        </div>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit,minmax(260px,1fr))', gap: 16 }}>
          <div style={card}>
            <Table title="Top pages" rows={s.topPages} />
          </div>
          <div style={card}>
            <Table title="CTA clicks" rows={s.topCtas} />
          </div>
          <div style={card}>
            <Table title="Referrers" rows={s.referrers} />
          </div>
          <div style={card}>
            <Table title="Devices" rows={s.devices} />
          </div>
        </div>
      </>
    )
  }
  return (
    <DefaultTemplate
      i18n={initPageResult.req.i18n}
      locale={initPageResult.locale}
      params={params}
      payload={initPageResult.req.payload}
      permissions={initPageResult.permissions}
      searchParams={searchParams}
      user={initPageResult.req.user || undefined}
      visibleEntities={initPageResult.visibleEntities}
    >
      <div className="gutter--left gutter--right" style={{ paddingTop: 24, paddingBottom: 48 }}>
        <h1 style={{ marginBottom: 8 }}>Site analytics</h1>
        {content}
      </div>
    </DefaultTemplate>
  )
}
