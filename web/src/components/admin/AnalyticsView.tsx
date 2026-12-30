import React from 'react'
import type { AdminViewServerProps } from 'payload'
import { DefaultTemplate } from '@payloadcms/next/templates'
import { analytics } from '../../lib/app/account'

type Block = { rows: { value: string; count: number }[]; suppressedCells: number; suppressedPeople: number }

function Table({ title, b }: { title: string; b: Block }) {
  return (
    <section style={{ marginBottom: 28 }}>
      <h3 style={{ marginBottom: 8 }}>{title}</h3>
      {b.rows.length === 0 ? (
        <p style={{ opacity: 0.7 }}>Not enough answers yet (every group needs at least 10 people).</p>
      ) : (
        <table style={{ borderCollapse: 'collapse', minWidth: 320 }}>
          <tbody>
            {b.rows.map((r) => (
              <tr key={r.value}>
                <td style={{ padding: '4px 16px 4px 0' }}>{r.value}</td>
                <td style={{ padding: '4px 0', fontVariantNumeric: 'tabular-nums' }}>{r.count}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {b.suppressedCells > 0 && <p style={{ opacity: 0.6, fontSize: 12 }}>{b.suppressedCells} small group(s) hidden for privacy.</p>}
    </section>
  )
}

/** Admin-only aggregate view of the "get to know you" survey. Minors and non-consenting users are excluded. */
export async function AnalyticsView({ initPageResult, params, searchParams }: AdminViewServerProps) {
  const { req, permissions, visibleEntities, locale } = initPageResult
  const isAdmin = (req.user as { role?: string } | null)?.role === 'admin'
  const data = isAdmin ? await analytics(req.payload) : null
  return (
    <DefaultTemplate i18n={req.i18n} locale={locale} params={params} payload={req.payload} permissions={permissions} searchParams={searchParams} user={req.user ?? undefined} visibleEntities={visibleEntities}>
      <div style={{ padding: '32px 60px' }}>
        <h1>Audience analytics</h1>
        {!data ? (
          <p>Admins only.</p>
        ) : (
          <>
            <p style={{ opacity: 0.75, maxWidth: 640 }}>
              Aggregates of consenting adults only. Any group smaller than {data.k} people is hidden so nobody can be singled out (DPDP Act 2023 / GDPR purpose limitation). Respondents:{' '}
              {data.respondents ?? `fewer than ${data.k}`}.
            </p>
            <Table title="Age band" b={data.ageBand} />
            <Table title="Role" b={data.role} />
            <Table title="Gender" b={data.gender} />
            <Table title="What they make" b={data.makes} />
            <Table title="Languages" b={data.language} />
            <Table title="Heard about us from" b={data.heardFrom} />
            <Table title="Free → paid by role" b={data.conversionByRole} />
          </>
        )}
      </div>
    </DefaultTemplate>
  )
}
