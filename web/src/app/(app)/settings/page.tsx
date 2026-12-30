'use client'
import React, { useEffect, useState } from 'react'
import { api } from '../_ui/api'
import { I, RequireAuth, Shell, TourHost, useAction, useMe } from '../_ui/kit'
import { LanguageAI } from '../_ui/language-ai'
import { ApiKeys } from '../_ui/api-keys'

function Settings() {
  const { me, reload } = useMe()
  const { busy, run } = useAction()
  const u = me!.user!
  const [name, setName] = useState(u.name ?? '')
  const [keys, setKeys] = useState<any[] | null>(null)
  useEffect(() => {
    api('byok').then((r) => setKeys(r.keys)).catch(() => setKeys([]))
  }, [])
  return (
    <Shell title="Settings">
      <div className="page" style={{ maxWidth: 1080 }}>
        <h1>Settings</h1>

        <section className="card col" style={{ gap: 14, marginTop: 18 }} data-tour="lai" id="language-ai">
          <div className="row wrap">
            <div style={{ flex: '1 1 260px', minWidth: 0 }}>
              <h2 className="vk-serif" style={{ fontSize: 30, margin: 0 }}>
                Language &amp; AI
              </h2>
              <p className="muted" style={{ margin: '4px 0 0' }}>
                For each language, choose who transcribes, writes Roman script and translates. Changes save instantly and apply to the next job.
              </p>
            </div>
            <a className="btn sm" href="/settings/ai" data-testid="manage-keys" data-help="Add, test or remove your own AI keys">
              <I.key width={14} height={14} /> Your AI keys{keys ? ` (${keys.length})` : ''}
            </a>
          </div>
          <LanguageAI />
        </section>

        <section className="card col" style={{ gap: 12, marginTop: 18 }} data-tour="apikeys" id="api-keys">
          <h2 className="vk-serif" style={{ fontSize: 30, margin: 0 }}>
            API keys
          </h2>
          <ApiKeys />
        </section>

        <section className="card col" style={{ gap: 12, marginTop: 18 }} data-tour="account">
          <h2 className="vk-serif" style={{ fontSize: 30, margin: 0 }}>
            Account
          </h2>
          <div className="kv" style={{ gridTemplateColumns: 'minmax(64px, 140px) minmax(0, 1fr)' }}>
            <span className="muted">Email</span>
            <span>{u.email}</span>
            <span className="muted">Plan</span>
            <span>
              {u.plan.name} · <a href="/plans">change</a>
            </span>
            <label className="muted" htmlFor="nm">
              Name
            </label>
            <span className="row">
              <input id="nm" className="input" value={name} maxLength={80} onChange={(e) => setName(e.target.value)} data-testid="name" />
              <button className="btn sm" disabled={busy !== null || name === (u.name ?? '')} onClick={() => run('name', async () => { await api('me/preferences', { method: 'PATCH', body: { name } }); await reload() }, 'Saved')} data-testid="save-name">
                Save
              </button>
            </span>
          </div>
          <div className="row wrap">
            <a className="btn sm" href="/dashboard#devices">
              Signed-in devices
            </a>
            <a className="btn sm" href="/api/me/export" download data-testid="export-data" data-help="Everything we keep about you, as one JSON file">
              Download my data
            </a>
            <button className="btn sm" onClick={() => run('tour', () => api('me/preferences', { method: 'PATCH', body: { tourDone: false } }), 'Tours will show again')} data-testid="reset-tours">
              Show the tours again
            </button>
          </div>
        </section>
      </div>
    </Shell>
  )
}

const STEPS = [
  { sel: '[data-tour="lai"]', title: 'Language & AI', body: 'Pick built-in or your own provider per language and per job: transcribe, Roman script, translate.' },
  { sel: '[data-testid="manage-keys"]', title: 'Your keys', body: 'Add a key from Groq, OpenAI, Gemini, Sarvam or a local model. We test it without spending your credit.' },
  { sel: '[data-tour="apikeys"]', title: 'API keys', body: 'Create a personal key to connect Claude or another MCP app to your projects. Revoke it any time.' },
  { sel: '[data-tour="account"]', title: 'Your account', body: 'Name, plan, devices and a copy of all your data.' },
]

function WithTour() {
  const { me } = useMe()
  return (
    <TourHost steps={STEPS} autoStart={!me?.user?.tourDone}>
      <Settings />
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
