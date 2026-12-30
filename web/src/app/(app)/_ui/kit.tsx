'use client'
import React, { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from 'react'
import { usePathname, useRouter } from 'next/navigation'
import { api, fmtBytes } from './api'

// ------------------------------------------------------------------ icons (hand-drawn, 24px grid)
const P = (d: string) => (p: React.SVGProps<SVGSVGElement>) => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.7} strokeLinecap="round" strokeLinejoin="round" aria-hidden {...p}>
    <path d={d} />
  </svg>
)
export const I = {
  home: P('M3 11.5 12 4l9 7.5M5.5 10v9.5h13V10'),
  plus: P('M12 5v14M5 12h14'),
  captions: P('M4 6h16v12H4zM7.5 11h3.5M13 11h3.5M7.5 14.5h6M15.5 14.5h1'),
  text: P('M5 6h14M12 6v13M9 19h6'),
  style: P('M12 3c4.97 0 9 3.58 9 8 0 2.5-2 4-4 4h-2a2 2 0 0 0-1.5 3.3c.4.5.5 1.2.1 1.7-.4.6-1 .9-1.6.9-4.97 0-9-3.98-9-8.9C3 7.13 7.03 3 12 3zM7.5 11h.01M10.5 7.5h.01M15 7.5h.01'),
  font: P('M4 19 9.5 5h1L16 19M6.3 14h7.4M17 19v-7a2.5 2.5 0 0 1 5 0'),
  music: P('M9 18V6l11-2v12M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z'),
  trim: P('M6 4v16M18 4v16M6 12h3M15 12h3M10 8l4 8M14 8l-4 8'),
  filter: P('M12 3a9 9 0 1 0 0 18V3zM12 3a9 9 0 0 1 0 18'),
  canvas: P('M7 3h10v18H7zM3 7h2M3 17h2M19 7h2M19 17h2'),
  export: P('M12 15V3M7 8l5-5 5 5M4 15v5h16v-5'),
  search: P('M10.5 18a7.5 7.5 0 1 1 0-15 7.5 7.5 0 0 1 0 15zM21 21l-5.2-5.2'),
  help: P('M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.2a2.6 2.6 0 0 1 5 .8c0 1.8-2.5 2.2-2.5 3.9M12 17h.01'),
  play: P('M7 4.5v15l12-7.5z'),
  pause: P('M8 5v14M16 5v14'),
  split: P('M12 3v18M8 7l-4 5 4 5M16 7l4 5-4 5'),
  trash: P('M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3'),
  star: P('M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.8l-5.2 2.8 1-5.8L3.5 9.7l5.9-.9z'),
  gear: P('M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2V21a2 2 0 0 1-4 0v-.1a1.7 1.7 0 0 0-2.9-1.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1A1.7 1.7 0 0 0 3 15.9H3a2 2 0 0 1 0-4h.1A1.7 1.7 0 0 0 4.3 9l-.1-.1A2 2 0 1 1 7 6.1l.1.1A1.7 1.7 0 0 0 10 5V3a2 2 0 0 1 4 0v.1a1.7 1.7 0 0 0 2.9 1.2l.1-.1A2 2 0 1 1 19.9 7l-.1.1A1.7 1.7 0 0 0 21 9.9V10a2 2 0 0 1 0 4z'),
  spark: P('M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M6 18l2.5-2.5M15.5 8.5 18 6'),
  card: P('M3 6h18v12H3zM3 10h18'),
  back: P('M15 5l-7 7 7 7'),
  key: P('M15 7a4 4 0 1 1-3.6 5.7L4 20H2v-2l1-1h2v-2h2l3.3-3.3A4 4 0 0 1 15 7zM16 8h.01'),
  undo: P('M9 14 4 9l5-5M4 9h11a5 5 0 0 1 0 10h-3'),
}

// ------------------------------------------------------------------ toasts
type Toast = { id: number; text: string; kind: 'info' | 'error' | 'success' }
const ToastCtx = createContext<(text: string, kind?: Toast['kind']) => void>(() => {})
export const useToast = () => useContext(ToastCtx)

export function Providers({ children }: { children: React.ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([])
  const push = useCallback((text: string, kind: Toast['kind'] = 'info') => {
    const id = Date.now() + Math.random()
    setToasts((t) => [...t, { id, text, kind }])
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4500)
  }, [])
  return (
    <ToastCtx.Provider value={push}>
      {children}
      <div className="toasts" role="status" aria-live="polite">
        {toasts.map((t) => (
          <div key={t.id} className={`toast ${t.kind}`} data-testid="toast">
            {t.text}
          </div>
        ))}
      </div>
    </ToastCtx.Provider>
  )
}

/** Wrap an async action: disables while running, toasts errors. */
export function useAction() {
  const toast = useToast()
  const [busy, setBusy] = useState<string | null>(null)
  const run = useCallback(
    async <T,>(name: string, fn: () => Promise<T>, okText?: string): Promise<T | undefined> => {
      setBusy(name)
      try {
        const r = await fn()
        if (okText) toast(okText, 'success')
        return r
      } catch (e) {
        toast((e as Error).message || 'Something went wrong', 'error')
        return undefined
      } finally {
        setBusy(null)
      }
    },
    [toast],
  )
  return { busy, run }
}

export function Modal({ title, onClose, children, wide }: { title: string; onClose: () => void; children: React.ReactNode; wide?: boolean }) {
  useEffect(() => {
    const k = (e: KeyboardEvent) => e.key === 'Escape' && onClose()
    window.addEventListener('keydown', k)
    return () => window.removeEventListener('keydown', k)
  }, [onClose])
  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className={`modal${wide ? ' wide' : ''}`} role="dialog" aria-modal aria-label={title}>
        <div className="row">
          <h3 className="grow">{title}</h3>
          <button className="btn icon sm ghost" onClick={onClose} aria-label="Close" data-help="Close this window">
            ✕
          </button>
        </div>
        {children}
      </div>
    </div>
  )
}

// ------------------------------------------------------------------ session
export type Me = {
  user: {
    id: number
    email: string
    name: string | null
    role: string
    emailVerified: boolean
    hasPassword: boolean
    google: boolean
    totpEnabled: boolean
    onboarded: boolean
    tourDone: boolean
    accountStatus: string
    preferences: Record<string, any>
    plan: { slug: string; name: string; devices: number; maxHeight: number; maxFps: number }
    planExpiresAt: string | null
  } | null
  minutes?: { seconds: number; minutes: number; grantedSeconds: number; nextExpiry: string | null }
}

const MeCtx = createContext<{ me: Me | null; reload: () => Promise<void> }>({ me: null, reload: async () => {} })
export const useMe = () => useContext(MeCtx)

export function RequireAuth({ children }: { children: React.ReactNode }) {
  const [me, setMe] = useState<Me | null>(null)
  const router = useRouter()
  const path = usePathname()
  const reload = useCallback(async () => {
    const m = await api<Me>('auth/me').catch(() => ({ user: null }) as Me)
    setMe(m)
    if (!m.user) router.replace(`/sign-in?next=${encodeURIComponent(path)}`)
  }, [router, path])
  useEffect(() => {
    void reload()
  }, [reload])
  if (!me?.user) return <div className="page muted">Loading…</div>
  return <MeCtx.Provider value={{ me, reload }}>{children}</MeCtx.Provider>
}

// ------------------------------------------------------------------ meters
export function MinutesPill() {
  const { me } = useMe()
  const m = me?.minutes
  if (!m) return null
  if (me?.user && !me.user.emailVerified && m.grantedSeconds === 0) {
    return (
      <a className="meter-pill" href="/dashboard" data-testid="minutes-pill" data-help="Confirm your email to unlock your free minutes.">
        <span style={{ width: 8, height: 8, borderRadius: 9, background: 'var(--faint)' }} />
        Confirm email<span className="hide-m"> to unlock minutes</span>
      </a>
    )
  }
  const reset = m.nextExpiry ? new Date(m.nextExpiry).toLocaleDateString(undefined, { day: 'numeric', month: 'short' }) : null
  return (
    <a className="meter-pill" href="/plans" data-testid="minutes-pill" data-help="Minutes left for captions and Auto Trim. One shared allowance.">
      <span style={{ width: 8, height: 8, borderRadius: 9, background: m.minutes > 2 ? 'var(--jade)' : 'var(--vermilion)' }} />
      <b>{m.minutes}</b> min<span className="hide-m"> left</span>{reset ? <span className="faint hide-m"> · resets {reset}</span> : null}
    </a>
  )
}

export function Meter({ label, used, total, unit = 'min', show = 'left', empty, testid }: { label: string; used: number; total: number; unit?: 'min' | 'bytes'; show?: 'left' | 'used'; empty?: string; testid?: string }) {
  const usedC = Math.max(0, Math.min(used, total))
  const pct = total > 0 ? (usedC / total) * 100 : 0
  const left = Math.max(0, total - usedC)
  const f = (v: number) => (unit === 'bytes' ? fmtBytes(v) : `${Math.floor(v / 60)} min`)
  const value = show === 'used' ? usedC : left
  return (
    <div className="meter" data-testid={testid}>
      <div className="row">
        <span className="grow">{label}</span>
        {total > 0 || !empty ? (
          <>
            <b style={{ fontVariantNumeric: 'tabular-nums' }}>{f(value)}</b>
            <span className="faint">{show === 'used' ? 'used of' : 'left of'} {f(total)}</span>
          </>
        ) : null}
      </div>
      {total > 0 || !empty ? (
        <div className="bar" role="meter" aria-valuemin={0} aria-valuemax={total} aria-valuenow={show === 'used' ? usedC : left} aria-label={label}>
          <span style={{ width: total > 0 ? `${show === 'used' ? pct : 100 - pct}%` : '0%' }} />
        </div>
      ) : (
        <p className="meter-empty">{empty}</p>
      )}
    </div>
  )
}

// ------------------------------------------------------------------ shell
const NAV = [
  { href: '/dashboard', label: 'Home', icon: I.home, help: 'Your projects, minutes and storage' },
  { href: '/styles', label: 'Styles', icon: I.style, help: 'Browse and favourite caption styles' },
  { href: '/plans', label: 'Plans', icon: I.card, help: 'Minutes, plans and top-ups' },
  { href: '/settings', label: 'Settings', icon: I.gear, help: 'Account, devices, security, your own AI keys, API' },
]

export function Logo() {
  return (
    <a className="logo" href="/dashboard" aria-label="Vaakya home">
      <i>व</i> Vaakya
    </a>
  )
}

export function Shell({ children, title, actions }: { children: React.ReactNode; title?: string; actions?: React.ReactNode }) {
  const path = usePathname()
  const [search, setSearch] = useState(false)
  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setSearch(true)
      }
    }
    window.addEventListener('keydown', k)
    return () => window.removeEventListener('keydown', k)
  }, [])
  const { me } = useMe()
  const u = me?.user
  const isActive = (href: string) => path === href || (href !== '/dashboard' && path.startsWith(href))
  return (
    <div className="shell">
      <nav className="side" aria-label="Main">
        <div className="side-head">
          <Logo />
        </div>
        <a className={`side-new${isActive('/new') ? ' on' : ''}`} href="/new" data-help="Start a project from a video or audio file" aria-current={isActive('/new') ? 'page' : undefined}>
          <I.plus width={16} height={16} />
          <span className="grow">New project</span>
        </a>
        <div className="side-group">
          {NAV.map((n) => (
            <a key={n.href} className="nav" href={n.href} aria-current={isActive(n.href) ? 'page' : undefined} data-help={n.help}>
              <n.icon width={16} height={16} />
              <span>{n.label}</span>
            </a>
          ))}
        </div>
        <div className="spacer side-extra" />
        <button className="side-search side-extra" onClick={() => setSearch(true)} data-help="Search tools, styles, fonts and projects">
          <I.search width={14} height={14} />
          <span className="grow">Search</span>
          <kbd>Ctrl K</kbd>
        </button>
        {u && (
          <a className="side-me side-extra" href="/settings" data-help="Account and devices">
            <span className="avatar" aria-hidden="true">{(u.name || u.email).slice(0, 1).toUpperCase()}</span>
            <span className="grow" style={{ minWidth: 0 }}>
              <span className="who">{u.name || u.email}</span>
              <span className="plan">{u.plan.name} plan</span>
            </span>
          </a>
        )}
      </nav>
      <div className="main">
        <header className="top">
          <div className="grow top-title">{title}</div>
          {actions}
          <button className="btn sm hide-d" onClick={() => setSearch(true)} data-testid="open-search" data-help="Search tools, styles, fonts and projects (Ctrl K)">
            <I.search width={16} height={16} /> <span className="hide-m">Search</span>
          </button>
          <MinutesPill />
          <HelpButton />
        </header>
        {children}
      </div>
      {search && <SearchPalette onClose={() => setSearch(false)} />}
    </div>
  )
}

// ------------------------------------------------------------------ search palette
export const TOOLS = [
  { id: 'captions', label: 'Captions — edit words and timing', href: '?tool=captions' },
  { id: 'style', label: 'Caption styles', href: '?tool=style' },
  { id: 'font', label: 'Font picker', href: '?tool=font' },
  { id: 'text', label: 'Text overlay', href: '?tool=text' },
  { id: 'music', label: 'Add music', href: '?tool=music' },
  { id: 'trim', label: 'Auto Trim — remove pauses and fillers', href: '?tool=trim' },
  { id: 'filter', label: 'Filters and colour', href: '?tool=filter' },
  { id: 'canvas', label: 'Canvas size and aspect', href: '?tool=canvas' },
  { id: 'language', label: 'Language and script (Native / Roman / Translate)', href: '?tool=captions' },
  { id: 'export', label: 'Export video or subtitles', href: '?tool=export' },
  { id: 'byok', label: 'Use your own AI keys', href: '/settings/ai' },
  { id: 'devices', label: 'Signed-in devices', href: '/settings#devices' },
  { id: 'plans', label: 'Plans and top-ups', href: '/plans' },
]

export function SearchPalette({ onClose }: { onClose: () => void }) {
  const [q, setQ] = useState('')
  const [res, setRes] = useState<{ projects: any[]; styles: any[]; fonts: any[] }>({ projects: [], styles: [], fonts: [] })
  const router = useRouter()
  const path = usePathname()
  useEffect(() => {
    if (!q.trim()) return setRes({ projects: [], styles: [], fonts: [] })
    const t = setTimeout(() => {
      api(`search?q=${encodeURIComponent(q)}`).then(setRes).catch(() => {})
    }, 160)
    return () => clearTimeout(t)
  }, [q])
  const tools = useMemo(() => TOOLS.filter((t) => t.label.toLowerCase().includes(q.toLowerCase())).slice(0, 6), [q])
  const inEditor = path.startsWith('/editor/')
  const go = (href: string) => {
    onClose()
    if (href.startsWith('?')) router.push(inEditor ? `${path}${href}` : '/new')
    else router.push(href)
  }
  return (
    <div className="overlay" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="palette" role="dialog" aria-label="Search">
        <input autoFocus placeholder="Search tools, styles, fonts, projects…" value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && onClose()} data-testid="search-input" />
        {tools.length > 0 && <div className="group">Tools</div>}
        {tools.map((t) => (
          <button key={t.id} className="res" onClick={() => go(t.href)}>
            <I.spark width={16} height={16} /> {t.label}
          </button>
        ))}
        {res.projects.length > 0 && <div className="group">Projects</div>}
        {res.projects.map((p) => (
          <button key={p.id} className="res" onClick={() => go(`/editor/${p.id}`)}>
            <I.captions width={16} height={16} /> {p.title}
          </button>
        ))}
        {res.styles.length > 0 && <div className="group">Styles</div>}
        {res.styles.map((s) => (
          <button key={s.id} className="res" onClick={() => go(inEditor ? `${path}?tool=style&style=${s.id}` : `/styles?q=${encodeURIComponent(s.name)}`)}>
            <I.style width={16} height={16} /> {s.name} <span className="faint">· {s.group}</span>
          </button>
        ))}
        {res.fonts.length > 0 && <div className="group">Fonts</div>}
        {res.fonts.map((f) => (
          <button key={f.id} className="res" onClick={() => go(inEditor ? `${path}?tool=font&font=${encodeURIComponent(f.family)}` : `/styles?font=${encodeURIComponent(f.family)}`)}>
            <I.font width={16} height={16} /> {f.family}
          </button>
        ))}
        {q && !tools.length && !res.projects.length && !res.styles.length && !res.fonts.length && <div className="group">No results</div>}
        <div style={{ height: 8 }} />
      </div>
    </div>
  )
}

// ------------------------------------------------------------------ help: hover tips + replayable tour
export type TourStep = { sel: string; title: string; body: string }

export const TourCtx = createContext<{ start: () => void }>({ start: () => {} })

export function HelpButton() {
  const { start } = useContext(TourCtx)
  const [tips, setTips] = useState(false)
  useHoverTips(tips)
  return (
    <div className="row" style={{ gap: 4 }}>
      <button className="btn sm" onClick={start} data-testid="help" data-help="Replay the short tour">
        <I.help width={16} height={16} /> <span className="hide-m">Show me</span>
      </button>
      <button className="btn sm ghost" aria-pressed={tips} onClick={() => setTips((t) => !t)} data-testid="tips-toggle" data-help="Explain every button in one line on hover">
        ?
      </button>
    </div>
  )
}

/** One-line explanations for anything with data-help, on hover/focus/tap. */
export function useHoverTips(on: boolean) {
  useEffect(() => {
    if (!on) return
    const tip = document.createElement('div')
    tip.className = 'helptip'
    tip.style.display = 'none'
    document.body.appendChild(tip)
    const show = (e: Event) => {
      const el = (e.target as HTMLElement)?.closest?.('[data-help]') as HTMLElement | null
      if (!el) return (tip.style.display = 'none')
      const r = el.getBoundingClientRect()
      tip.textContent = el.dataset.help ?? ''
      tip.style.display = 'block'
      tip.style.left = `${Math.min(window.innerWidth - 270, Math.max(8, r.left))}px`
      tip.style.top = `${r.bottom + 8 > window.innerHeight - 60 ? r.top - 44 : r.bottom + 8}px`
    }
    document.addEventListener('mouseover', show)
    document.addEventListener('focusin', show)
    return () => {
      document.removeEventListener('mouseover', show)
      document.removeEventListener('focusin', show)
      tip.remove()
    }
  }, [on])
}

export function TourHost({ steps, children, autoStart }: { steps: TourStep[]; children: React.ReactNode; autoStart?: boolean }) {
  const [i, setI] = useState<number | null>(null)
  const [rect, setRect] = useState<DOMRect | null>(null)
  const started = useRef(false)
  const start = useCallback(() => setI(0), [])
  useEffect(() => {
    if (autoStart && !started.current) {
      started.current = true
      setTimeout(() => setI(0), 600)
    }
  }, [autoStart])
  useEffect(() => {
    if (i === null) return
    const step = steps[i]
    const el = step ? (document.querySelector(step.sel) as HTMLElement | null) : null
    el?.scrollIntoView({ block: 'nearest' })
    setRect(el ? el.getBoundingClientRect() : null)
  }, [i, steps])
  const finish = useCallback(() => {
    setI(null)
    void api('me/preferences', { method: 'PATCH', body: { tourDone: true } }).catch(() => {})
  }, [])
  const step = i !== null ? steps[i] : null
  const pos = rect ? { left: Math.min(window.innerWidth - 352, Math.max(12, rect.left)), top: rect.bottom + 14 > window.innerHeight - 180 ? Math.max(12, rect.top - 190) : rect.bottom + 14 } : { left: 24, top: 80 }
  return (
    <TourCtx.Provider value={{ start }}>
      {children}
      {step && (
        <>
          {rect && <div className="tour-ring" style={{ left: rect.left - 6, top: rect.top - 6, width: rect.width + 12, height: rect.height + 12 }} />}
          <div className="tour" style={pos} role="dialog" aria-label="Tour" data-testid="tour">
            <div className="row">
              <div className="dots grow">
                {steps.map((_, k) => (
                  <i key={k} className={k === i ? 'on' : ''} />
                ))}
              </div>
              <button className="btn sm ghost" onClick={finish} data-testid="tour-skip">
                Skip
              </button>
            </div>
            <h4 style={{ margin: '10px 0 4px', fontSize: 17 }}>{step.title}</h4>
            <p style={{ margin: '0 0 12px', fontSize: 14 }}>{step.body}</p>
            <div className="row">
              {i! > 0 && (
                <button className="btn sm ghost" onClick={() => setI(i! - 1)}>
                  Back
                </button>
              )}
              <div className="spacer" />
              <button className="btn sm" onClick={() => (i! + 1 < steps.length ? setI(i! + 1) : finish())} data-testid="tour-next">
                {i! + 1 < steps.length ? 'Next' : 'Got it'}
              </button>
            </div>
          </div>
        </>
      )}
    </TourCtx.Provider>
  )
}

// ------------------------------------------------------------------ Turnstile
declare global {
  interface Window {
    turnstile?: { render: (el: HTMLElement, o: Record<string, unknown>) => string; reset: (id?: string) => void; remove: (id: string) => void }
  }
}

export function useAuthConfig() {
  const [cfg, setCfg] = useState<{ turnstileSiteKey: string; google: boolean } | null>(null)
  useEffect(() => {
    api('auth/config').then(setCfg).catch(() => setCfg({ turnstileSiteKey: '', google: false }))
  }, [])
  return cfg
}

/** Cloudflare Turnstile widget; `onToken` gets a fresh token (or '' when the site key isn't configured in dev). */
export function Turnstile({ siteKey, action, onToken }: { siteKey: string; action: string; onToken: (t: string) => void }) {
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!siteKey) {
      onToken('')
      return
    }
    let id: string | null = null
    let dead = false
    const mount = () => {
      if (dead || !ref.current || !window.turnstile) return
      id = window.turnstile.render(ref.current, { sitekey: siteKey, action, theme: 'dark', callback: (t: string) => onToken(t), 'expired-callback': () => onToken('') })
    }
    if (window.turnstile) mount()
    else {
      const s = document.querySelector('script[data-turnstile]') as HTMLScriptElement | null
      const el = s ?? Object.assign(document.createElement('script'), { src: 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit', async: true })
      el.dataset.turnstile = '1'
      el.addEventListener('load', mount)
      if (!s) document.head.appendChild(el)
    }
    return () => {
      dead = true
      if (id && window.turnstile) window.turnstile.remove(id)
    }
  }, [siteKey, action, onToken])
  return <div ref={ref} data-testid="turnstile" style={{ minHeight: siteKey ? 65 : 0 }} />
}
