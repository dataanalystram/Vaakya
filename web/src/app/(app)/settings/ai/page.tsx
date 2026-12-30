'use client'
import React, { Suspense, useCallback, useEffect, useState } from 'react'
import { useSearchParams } from 'next/navigation'
import { api } from '../../_ui/api'
import { RequireAuth, Shell, TourHost, useAction } from '../../_ui/kit'
import { DeviceKeyCard } from '../../_ui/device-key-card'

type Provider = { id: string; name: string; kinds: string[]; oneLiner: string; freeTier: boolean; local?: boolean; keyUrl: string; steps: string[]; needsKey: boolean; needsBaseUrl?: boolean; defaultBaseUrl?: string; testable: boolean }
type Saved = { provider: string; masked: string | null; baseUrl: string | null; status: string; lastTestedAt: string | null; lastError: string | null; useFor: string[] }

const SECTIONS: { id: string; title: string; sub: string; pick: (p: Provider) => boolean }[] = [
  { id: 'asr', title: 'Transcription (cloud)', sub: 'Turns speech into captions. Some also do voice-over or polish.', pick: (p) => !p.local && p.kinds[0] === 'asr' },
  { id: 'llm', title: 'Caption polish & translation (cloud)', sub: 'Cleans up Hinglish, names and punctuation; translates. Groq, OpenAI and Gemini above work here too.', pick: (p) => !p.local && p.kinds[0] === 'llm' },
  { id: 'local', title: 'Free, on your own computer', sub: 'Nothing leaves your machine. Needs the app running while you work.', pick: (p) => Boolean(p.local) },
]
const KIND_LABEL: Record<string, string> = { asr: 'Captions', llm: 'Polish & translate', tts: 'Voice-over' }

const STATUS: Record<string, [string, string]> = {
  ok: ['Working', 'jade'],
  'format-ok': ['Looks right (not checked online)', 'warn'],
  failed: ['Not working', 'warn'],
  untested: ['Saved — not tested yet', ''],
}

function Card({ p, saved, reload }: { p: Provider; saved?: Saved; reload: () => Promise<void> }) {
  const [open, setOpen] = useState(false)
  const [key, setKey] = useState('')
  const [base, setBase] = useState(saved?.baseUrl ?? p.defaultBaseUrl ?? '')
  const { busy, run } = useAction()
  const st = saved ? STATUS[saved.status] ?? ['', ''] : null
  return (
    <div className="card" data-testid={`provider-${p.id}`}>
      <div className="row wrap">
        <strong style={{ fontSize: 16 }}>{p.name}</strong>
        {p.freeTier && <span className="badge free">Free tier</span>}
        {p.kinds.map((k) => (
          <span key={k} className="badge">
            {KIND_LABEL[k]}
          </span>
        ))}
        <div className="spacer" />
        {st && <span className={`chip ${st[1]}`}>{st[0]}</span>}
      </div>
      <p className="muted" style={{ margin: '6px 0 12px' }}>
        {p.oneLiner}
      </p>
      {saved && (
        <div className="row wrap" style={{ marginBottom: 10, fontSize: 13 }}>
          <span className="vk-mono">{saved.masked ?? saved.baseUrl}</span>
          {saved.lastError && <span className="err">{saved.lastError}</span>}
        </div>
      )}
      <div className="row wrap">
        <button className="btn sm" onClick={() => setOpen((o) => !o)} aria-expanded={open} data-testid={`setup-${p.id}`}>
          {saved ? 'Change' : p.needsKey ? 'Add key' : 'Set up'}
        </button>
        {saved && (
          <button className="btn sm" disabled={busy !== null} onClick={() => run('test', async () => { await api(`byok/${p.id}/test`, { method: 'POST' }); await reload() })} data-testid={`test-${p.id}`} data-help="Makes one free, read-only call to the provider to check the key">
            {busy === 'test' ? 'Testing…' : 'Test key'}
          </button>
        )}
        {saved && (
          <button className="btn sm danger" disabled={busy !== null} onClick={() => run('del', async () => { await api(`byok/${p.id}`, { method: 'DELETE' }); await reload() }, 'Key deleted')} data-testid={`delete-${p.id}`}>
            Delete
          </button>
        )}
      </div>
      {open && (
        <div className="col" style={{ marginTop: 14 }}>
          <ol style={{ margin: 0, paddingLeft: 20 }} className="muted">
            {p.steps.map((s, i) => (
              <li key={i} style={{ marginBottom: 4 }}>
                {s}
              </li>
            ))}
          </ol>
          <a href={p.keyUrl} target="_blank" rel="noopener noreferrer" className="btn sm" style={{ alignSelf: 'flex-start' }} data-testid={`keyurl-${p.id}`}>
            {p.local ? 'Get it' : 'Get your key'} ↗
          </a>
          {(p.needsBaseUrl || p.local) && (
            <div className="field">
              <label>Address</label>
              <input className="input vk-mono" value={base} onChange={(e) => setBase(e.target.value)} placeholder={p.defaultBaseUrl} data-testid={`base-${p.id}`} />
            </div>
          )}
          {(p.needsKey || p.id === 'openai-compatible') && (
            <div className="field">
              <label>Paste your key</label>
              <input className="input vk-mono" type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} placeholder={p.needsKey ? 'Paste here' : 'Optional'} data-testid={`key-${p.id}`} />
            </div>
          )}
          <button
            className="btn primary sm"
            style={{ alignSelf: 'flex-start' }}
            disabled={busy !== null || (p.needsKey && !key)}
            data-testid={`save-${p.id}`}
            onClick={() =>
              run(
                'save',
                async () => {
                  await api(`byok/${p.id}`, { method: 'PUT', body: { key, baseUrl: base } })
                  setKey('')
                  setOpen(false)
                  await api(`byok/${p.id}/test`, { method: 'POST' }).catch(() => {})
                  await reload()
                },
                'Saved',
              )
            }
          >
            Save &amp; test
          </button>
        </div>
      )}
    </div>
  )
}

function ByokPage() {
  const sp = useSearchParams()
  const welcome = sp.get('welcome') === '1'
  const [data, setData] = useState<{ providers: Provider[]; keys: Saved[] } | null>(null)
  const reload = useCallback(async () => setData(await api('byok')), [])
  useEffect(() => {
    void reload()
  }, [reload])
  return (
    <Shell title="Use your own AI" actions={welcome ? <a className="btn primary sm" href="/dashboard" data-testid="byok-continue">Skip for now →</a> : null}>
      <div className="page">
        <h1>Use your own AI</h1>
        <p className="muted" style={{ maxWidth: 720 }}>
          {welcome ? 'Optional last step. ' : ''}Already have a key from Groq, OpenAI, Google or others — or run models on your own computer? Connect it and your transcriptions run on <b>your</b> account: they don't use your Vaakya minutes (fair-use limits still apply).
        </p>
        <div className="card flat" style={{ margin: '16px 0 24px', fontSize: 14 }}>
          <b>Privacy:</b> keys are encrypted (envelope encryption) and never shown again in full. They are used only for your own jobs, never shared, and you can delete them any time. Audio you transcribe this way is sent to that provider under their terms.
        </div>
        <section style={{ marginBottom: 28 }}>
          <h2 className="vk-serif" style={{ fontSize: 30, margin: '0 0 4px' }}>
            Key that never leaves your device
          </h2>
          <p className="muted" style={{ marginTop: 0 }}>
            The most private way to bring your own key. Works in this browser; add it again on another device.
          </p>
          <div className="grid c2">
            <DeviceKeyCard />
          </div>
        </section>
        {!data ? (
          <p className="muted">Loading…</p>
        ) : (
          SECTIONS.map((s) => (
            <section key={s.id} style={{ marginBottom: 28 }}>
              <h2 className="vk-serif" style={{ fontSize: 30, margin: '0 0 4px' }}>
                {s.title}
              </h2>
              <p className="muted" style={{ marginTop: 0 }}>
                {s.sub}
              </p>
              <div className="grid c2">
                {data.providers.filter(s.pick).map((p) => (
                  <Card key={p.id} p={p} saved={data.keys.find((k) => k.provider === p.id)} reload={reload} />
                ))}
              </div>
            </section>
          ))
        )}
      </div>
    </Shell>
  )
}

export default function Page() {
  return (
    <RequireAuth>
      <TourHost steps={[{ sel: '[data-testid="provider-groq"]', title: 'Free option', body: 'Groq and Google AI Studio have free tiers. Tap “Add key” and follow the three steps.' }]}>
        <Suspense fallback={null}>
          <ByokPage />
        </Suspense>
      </TourHost>
    </RequireAuth>
  )
}
