'use client'
import React, { useCallback, useEffect, useState } from 'react'
import { api } from '../_ui/api'
import { I, Meter, RequireAuth, Shell, TourHost, useAction, useMe, useToast } from '../_ui/kit'

type Project = { id: number; title: string; status: string; language?: string; updatedAt: string; aspect?: string; durationSec?: number }

const STATUS_LABEL: Record<string, string> = { draft: 'Draft', queued: 'Queued', processing: 'Captioning…', done: 'Ready', failed: 'Needs attention' }

function Dashboard() {
  const { me, reload } = useMe()
  const toast = useToast()
  const [summary, setSummary] = useState<any>(null)
  const [projects, setProjects] = useState<Project[] | null>(null)
  const [sessions, setSessions] = useState<any[]>([])
  const { busy, run } = useAction()

  const load = useCallback(async () => {
    const [s, p, d] = await Promise.all([api('me/summary'), api('projects?limit=50&sort=-updatedAt&depth=0'), api('auth/sessions')])
    setSummary(s)
    setProjects(p.docs)
    setSessions(d.sessions)
  }, [])
  useEffect(() => {
    void load()
    const after = sessionStorage.getItem('vk_after_welcome')
    if (after) {
      sessionStorage.removeItem('vk_after_welcome')
      window.location.assign(after) // plan picked on the marketing site before sign-up
      return
    }
    const n = sessionStorage.getItem('vk_notice')
    if (n) {
      toast(n)
      sessionStorage.removeItem('vk_notice')
    }
  }, [load, toast])

  const u = me!.user!
  const m = summary?.minutes
  return (
    <Shell title="Home" actions={<a className="btn primary sm" href="/new" aria-label="New project" data-testid="new-project" data-help="Start a new project from a video or audio file"><I.plus width={16} height={16} /> <span className="hide-m">New project</span></a>}>
      <div className="page">
        <h1>
          Namaste{u.name ? `, ${u.name.split(' ')[0]}` : ''}.
        </h1>
        <p className="muted">
          You're on <b>{u.plan.name}</b>.{' '}
          {!u.emailVerified && (
            <>
              Confirm your email to unlock your free minutes.{' '}
              <button className="btn sm" disabled={busy !== null} onClick={() => run('resend', () => api('auth/verify-email/resend', { method: 'POST' }), 'Confirmation email sent')} data-testid="resend-verify">
                Resend email
              </button>
            </>
          )}
        </p>

        <div className="grid c3" style={{ margin: '20px 0 28px' }} data-tour="meters">
          <div className="card">
            {m ? <Meter label="Minutes" used={m.grantedSeconds - m.seconds} total={m.grantedSeconds} empty={u.emailVerified ? "No minutes left. Top up on Plans." : "Locked until you confirm your email."} testid="meter-minutes" /> : <p className="muted">…</p>}
            <p className="hint" style={{ marginBottom: 0 }}>
              Captions and Auto Trim share one allowance. {m?.nextExpiry ? `Resets ${new Date(m.nextExpiry).toLocaleDateString()}.` : ''}
            </p>
          </div>
          <div className="card">
            {summary ? <Meter label="Cloud storage" used={summary.storage.usedBytes} total={summary.storage.quotaBytes} unit="bytes" show="used" testid="meter-storage" /> : <p className="muted">…</p>}
            <p className="hint" style={{ marginBottom: 0 }}>Uploaded media is kept {summary?.storage.retentionDays ?? '–'} days, then removed. Your captions and edits stay.</p>
          </div>
          <div className="card">
            {summary ? <Meter label="Cloud exports" used={summary.cloudExport.grantedSeconds - summary.cloudExport.seconds} total={summary.cloudExport.grantedSeconds} testid="meter-export" /> : <p className="muted">…</p>}
            <p className="hint" style={{ marginBottom: 0 }}>Up to 1080p30 in the cloud. 4K and 60 fps export on your own device with the desktop app.</p>
          </div>
        </div>

        <div className="row" style={{ marginBottom: 8 }}>
          <h2 className="section-title grow">
            Projects
          </h2>
          <a className="btn sm" href="/plans" data-testid="get-minutes">
            Get more minutes
          </a>
        </div>
        <div className="card" data-tour="projects">
          {!projects ? (
            <p className="muted">Loading…</p>
          ) : projects.length === 0 ? (
            <div className="col" style={{ alignItems: 'flex-start' }}>
              <p className="muted" style={{ margin: 0 }}>
                No projects yet. Drop in a video and get captions in a minute.
              </p>
              <a className="btn primary" href="/new" data-testid="empty-new">
                <I.plus width={16} height={16} /> Start your first project
              </a>
            </div>
          ) : (
            <div className="list" data-testid="project-list">
              {projects.map((p) => (
                <div className="item" key={p.id}>
                  <div className="thumb">{p.aspect ?? '9:16'}</div>
                  <div className="grow">
                    <a href={`/editor/${p.id}`} style={{ color: 'var(--paper)', fontWeight: 600 }} data-testid="open-project">
                      {p.title}
                    </a>
                    <div className="faint" style={{ fontSize: 13 }}>
                      {STATUS_LABEL[p.status] ?? p.status} · {p.language ? p.language.toUpperCase() : 'Auto language'} · edited {new Date(p.updatedAt).toLocaleString()}
                    </div>
                  </div>
                  <a className="btn sm" href={`/editor/${p.id}`}>
                    Open
                  </a>
                  <button
                    className="btn sm icon danger"
                    aria-label={`Delete ${p.title}`}
                    data-help="Delete this project"
                    disabled={busy !== null}
                    onClick={() => {
                      if (!confirm(`Delete “${p.title}”? This can't be undone.`)) return
                      void run('del', async () => {
                        await api(`projects/${p.id}`, { method: 'DELETE' })
                        await load()
                      }, 'Project deleted')
                    }}
                    data-testid="delete-project"
                  >
                    <I.trash width={16} height={16} />
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="row" style={{ margin: '28px 0 8px' }} id="devices">
          <h2 className="section-title grow">
            Signed-in devices
          </h2>
          <span className="faint">
            {sessions.length} of {u.plan.devices} on your plan
          </span>
        </div>
        <div className="card">
          <div className="list" data-testid="device-list">
            {sessions.map((s) => (
              <div className="item" key={s.id}>
                <div className="grow">
                  <b>{s.label}</b> {s.current && <span className="chip jade">This device</span>}
                  <div className="faint" style={{ fontSize: 13 }}>
                    Last active {new Date(s.lastSeenAt ?? s.createdAt).toLocaleString()} · {s.ipHint}
                  </div>
                </div>
                {!s.current && (
                  <button className="btn sm" disabled={busy !== null} onClick={() => run('rev', async () => { await api(`auth/sessions/${s.id}/revoke`, { method: 'POST' }); await load() }, 'Signed out')} data-testid="revoke-device">
                    Sign out
                  </button>
                )}
              </div>
            ))}
          </div>
          {sessions.length > 1 && (
            <button className="btn sm" style={{ marginTop: 10 }} disabled={busy !== null} onClick={() => run('others', async () => { await api('auth/sessions/revoke-others', { method: 'POST' }); await load(); await reload() }, 'Signed out of other devices')} data-testid="revoke-others">
              Sign out of all other devices
            </button>
          )}
        </div>
      </div>
    </Shell>
  )
}

const STEPS = [
  { sel: '[data-testid="new-project"]', title: 'Start here', body: 'Drop in a video or audio file. We caption it in its own language — native script or Roman.' },
  { sel: '[data-tour="meters"]', title: 'Your minutes', body: 'One simple allowance covers captions and Auto Trim. The meter is always in the top bar too.' },
  { sel: '[data-testid="open-search"]', title: 'Find anything', body: 'Search tools, 100+ caption styles and fonts. Shortcut: Ctrl K.' },
  { sel: '[data-testid="help"]', title: 'Help is always here', body: 'Tap “Show me” to replay this tour, or “?” to explain every button.' },
]

function WithTour() {
  const { me } = useMe()
  return (
    <TourHost steps={STEPS} autoStart={!me?.user?.tourDone}>
      <Dashboard />
    </TourHost>
  )
}

export default function Page() {
  return (
    <RequireAuth>
      <WithTour />
    </RequireAuth>
  )
}
