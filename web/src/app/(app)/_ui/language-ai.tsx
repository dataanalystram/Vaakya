'use client'
/**
 * "Language & AI" switcher: per language, which engine runs Transcribe / Roman script / Translate —
 * built-in Vaakya or one of the user's own providers. Every change PATCHes /api/me/routing at once
 * (the next job uses it). Used in Settings and inside the editor.
 */
import React, { useCallback, useEffect, useMemo, useState } from 'react'
import { api } from './api'
import { I, useToast } from './kit'

type Target = { type: 'builtin'; engine: string } | { type: 'byok'; provider: string; model?: string }
type Rule = { language: string; task: string; chain: Target[] }
export type RoutingView = {
  profile: { version: 1; rules: Rule[] }
  tasks: { id: string; kinds: string[] }[]
  languages: { code: string; name: string; native: string; group: 'indic' | 'world'; roman: boolean }[]
  providers: { id: string; name: string; kinds: string[]; local: boolean }[]
  keys: { provider: string; status: string }[]
  builtin: Record<string, Record<string, { engines: string[]; label: string }>>
}

const TASK_LABEL: Record<string, { label: string; help: string }> = {
  transcribe: { label: 'Transcribe', help: 'Speech → words with timings' },
  transliterate_roman: { label: 'Roman script', help: 'Native script → Roman (Hinglish style)' },
  translate: { label: 'Translate', help: 'Captions in another language' },
}

export function useRouting() {
  const [view, setView] = useState<RoutingView | null>(null)
  const [err, setErr] = useState<string | null>(null)
  const load = useCallback(() => api<RoutingView>('me/routing').then(setView).catch((e) => setErr((e as Error).message)), [])
  useEffect(() => {
    void load()
  }, [load])
  return { view, setView, err, reload: load }
}

/** Which rule applies (same order as the engine: language → group → *). */
export function effective(view: RoutingView, lang: string, task: string): { choice: string; from: string | null } {
  const l = view.languages.find((x) => x.code === lang)
  const keys = lang === '*' ? ['*'] : [lang, l?.group ?? 'world', '*']
  for (const k of keys) {
    const r = [...view.profile.rules].reverse().find((x) => x.task === task && x.language === k)
    if (r) {
      const t = r.chain[0]
      return { choice: t && t.type === 'byok' ? t.provider : 'builtin', from: k === lang ? null : k }
    }
  }
  return { choice: 'builtin', from: null }
}

export function LanguageAI({ languages: only, compact, onChange }: { languages?: string[]; compact?: boolean; onChange?: () => void }) {
  const { view, setView, err } = useRouting()
  const toast = useToast()
  const [q, setQ] = useState('')
  const [saving, setSaving] = useState<string | null>(null)
  const [shown, setShown] = useState<string[]>(only ?? [])

  useEffect(() => {
    if (only) setShown(only)
  }, [only])
  useEffect(() => {
    // Settings: languages the user already routes + their survey/preference languages; default Hindi + English
    if (!view || only) return
    const fromRules = view.profile.rules.map((r) => r.language).filter((c) => c !== '*' && c !== 'indic' && c !== 'world')
    setShown((s) => (s.length ? s : [...new Set(['*', ...fromRules, 'hi', 'en'])]))
  }, [view, only])

  const options = useCallback(
    (task: string) => {
      if (!view) return []
      const kinds = view.tasks.find((t) => t.id === task)?.kinds ?? []
      return view.providers
        .filter((p) => p.kinds.some((k) => kinds.includes(k)))
        .map((p) => {
          const key = view.keys.find((k) => k.provider === p.id)
          return { id: p.id, name: p.name, has: Boolean(key), failed: key?.status === 'failed' }
        })
    },
    [view],
  )

  const pick = async (lang: string, task: string, provider: string) => {
    const id = `${lang}:${task}`
    setSaving(id)
    try {
      const r = await api('me/routing', { method: 'PATCH', body: { language: lang, task, provider } })
      setView((v) => (v ? { ...v, profile: r.profile } : v))
      toast(provider === 'builtin' ? `${TASK_LABEL[task].label}: back to built-in` : `${TASK_LABEL[task].label} now uses ${view?.providers.find((p) => p.id === provider)?.name}`, 'success')
      onChange?.()
    } catch (e) {
      toast((e as Error).message, 'error')
    } finally {
      setSaving(null)
    }
  }

  const addable = useMemo(() => {
    if (!view) return []
    const s = q.trim().toLowerCase()
    return view.languages.filter((l) => !shown.includes(l.code) && (!s || l.name.toLowerCase().includes(s) || l.native.toLowerCase().includes(s) || l.code === s)).slice(0, 8)
  }, [view, q, shown])

  if (err) return <p className="err">{err}</p>
  if (!view) return <p className="muted">Loading your AI choices…</p>
  const noKeys = view.keys.length === 0

  return (
    <div className="col" style={{ gap: 14 }} data-testid="language-ai">
      {noKeys && (
        <div className="card flat row wrap" style={{ padding: 12 }}>
          <I.key width={18} height={18} />
          <span className="grow" style={{ fontSize: 13 }}>
            Everything runs on Vaakya's built-in engines. Add your own key to switch any language to your provider.
          </span>
          <a className="btn sm" href="/settings/ai" data-help="Add a key from Groq, OpenAI, Gemini, Sarvam and more">
            Add a key
          </a>
        </div>
      )}
      <div className="lai">
        <div className="lai-row lai-head">
          <span>Language</span>
          {view.tasks.map((t) => (
            <span key={t.id} title={TASK_LABEL[t.id]?.help}>
              {TASK_LABEL[t.id]?.label ?? t.id}
            </span>
          ))}
        </div>
        {shown.map((code) => {
          const l = view.languages.find((x) => x.code === code)
          const name = code === '*' ? 'All other languages' : l ? l.name : code
          return (
            <div className="lai-row" key={code} data-testid={`lai-${code}`}>
              <span className="lai-lang">
                <b>{name}</b>
                {l && <span className="faint">{l.native}</span>}
              </span>
              {view.tasks.map((t) => {
                const eff = effective(view, code, t.id)
                const b = view.builtin[code]?.[t.id] ?? view.builtin['*'][t.id]
                const builtinOff = b.engines.length === 0
                const opts = options(t.id)
                const id = `${code}:${t.id}`
                return (
                  <label key={t.id} className="lai-cell" data-task={TASK_LABEL[t.id]?.label}>
                    <span className="sr">
                      {name} — {TASK_LABEL[t.id]?.label}
                    </span>
                    <select
                      className="select"
                      value={eff.choice}
                      disabled={saving === id}
                      onChange={(e) => void pick(code, t.id, e.target.value)}
                      data-testid={`lai-${code}-${t.id}`}
                      data-help={builtinOff && eff.choice === 'builtin' ? 'No built-in engine for this yet — pick one of your providers' : `${TASK_LABEL[t.id]?.help}. Saved instantly.`}
                    >
                      <option value="builtin" disabled={builtinOff}>{builtinOff ? 'Built-in: not offered' : `Built-in · ${b.label}`}</option>
                      {opts.map((o) => (
                        <option key={o.id} value={o.id} disabled={!o.has || o.failed}>
                          {o.name}
                          {!o.has ? ' — add key first' : o.failed ? ' — key failed' : ''}
                        </option>
                      ))}
                    </select>
                    {eff.from && <span className="hint">from “{eff.from === '*' ? 'All other languages' : eff.from}”</span>}
                  </label>
                )
              })}
            </div>
          )
        })}
      </div>
      {!only && !compact && (
        <div className="field" style={{ maxWidth: 420 }}>
          <label className="label" htmlFor="lai-add">
            Set a different choice for another language
          </label>
          <input id="lai-add" className="input" placeholder="Search 80+ languages — Tamil, Español, हिन्दी…" value={q} onChange={(e) => setQ(e.target.value)} data-testid="lai-search" />
          {q && (
            <div className="words">
              {addable.map((l) => (
                <button key={l.code} className="word" onClick={() => (setShown((s) => [...s, l.code]), setQ(''))} data-testid={`lai-add-${l.code}`}>
                  {l.name} · {l.native}
                </button>
              ))}
              {!addable.length && <span className="faint">No match</span>}
            </div>
          )}
        </div>
      )}
      <p className="hint" style={{ margin: 0 }}>
        Built-in engines use your minutes. Your own provider bills you directly and doesn't use Vaakya minutes (fair-use limit applies). Transcription and Roman script follow these choices in every caption job and Roman-script export; translation follows them wherever Vaakya translates.
      </p>
    </div>
  )
}
