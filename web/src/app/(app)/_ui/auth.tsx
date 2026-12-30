'use client'
import React, { useCallback, useEffect, useState } from 'react'
import { useRouter, useSearchParams } from 'next/navigation'
import { api, ApiError, deviceId } from './api'
import { Logo, Turnstile, useAuthConfig } from './kit'

function Art() {
  const words = ['यह', 'वीडियो', 'देखो', 'yaar', '—', 'captions', 'in', 'seconds']
  const [k, setK] = useState(1)
  useEffect(() => {
    const t = setInterval(() => setK((x) => (x + 1) % words.length), 700)
    return () => clearInterval(t)
  }, [words.length])
  return (
    <aside className="auth-art">
      <Logo />
      <div className="col" style={{ gap: 28 }}>
        <h1>
          Every word,
          <br />
          <em>every language,</em>
          <br />
          on time.
        </h1>
        <div className="cue-demo" aria-hidden>
          {words.map((w, i) => (
            <span key={i} className={i === k ? 'hl' : ''}>
              {w}
            </span>
          ))}
        </div>
      </div>
      <p className="muted" style={{ maxWidth: 420, margin: 0 }}>
        Captions for Hindi, Tamil, Bengali and 12 more Indian languages — in the native script or Roman. Auto Trim, styles and export in one place.
      </p>
    </aside>
  )
}

const GoogleG = () => (
  <svg width="18" height="18" viewBox="0 0 48 48" aria-hidden>
    <path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z" />
    <path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z" />
    <path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z" />
    <path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z" />
  </svg>
)

export function AuthScreen({ mode }: { mode: 'sign-in' | 'sign-up' | 'forgot' | 'reset' | 'verify' }) {
  const cfg = useAuthConfig()
  const router = useRouter()
  const sp = useSearchParams()
  const next = sp.get('next') || '/dashboard'
  const [method, setMethod] = useState<'password' | 'code'>(sp.get('method') === 'code' ? 'code' : 'password')
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [name, setName] = useState('')
  const [code, setCode] = useState('')
  const [codeSent, setCodeSent] = useState(false)
  const [ticket, setTicket] = useState<string | null>(sp.get('mfa'))
  const [mfaCode, setMfaCode] = useState('')
  const [token, setToken] = useState('')
  const [tsKey, setTsKey] = useState(0)
  const [busy, setBusy] = useState(false)
  const [err, setErr] = useState<string | null>(sp.get('error'))
  const [info, setInfo] = useState<string | null>(null)
  const onToken = useCallback((t: string) => setToken(t), [])

  useEffect(() => {
    deviceId()
  }, [])

  useEffect(() => {
    if (mode !== 'verify') return
    const t = sp.get('token')
    if (!t) return setErr('This link is missing its token.')
    api('auth/verify-email', { body: { token: t, deviceId: deviceId() } })
      .then(() => setInfo('Email confirmed — your free minutes are ready.'))
      .catch((e) => setErr((e as Error).message))
  }, [mode, sp])

  const after = async (r: { mfaRequired?: boolean; ticket?: string; isNew?: boolean; signedOutDevices?: number }) => {
    if (r.mfaRequired && r.ticket) {
      setTicket(r.ticket)
      return
    }
    if (r.signedOutDevices) sessionStorage.setItem('vk_notice', `Signed in. Your oldest device was signed out (plan device limit).`)
    if (r.isNew) {
      // marketing-site funnel (capt-site-seo contract) + carry ?lang / ?plan from the site's sign-up links
      const sid = sessionStorage.getItem('vk-sid') ?? ''
      void fetch('/api/site-events/track', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ type: 'signup_complete', path: '/sign-up', sid }), keepalive: true }).catch(() => {})
      const lang = sp.get('lang')
      if (lang && /^[a-z]{2,3}$/.test(lang)) void api('me/preferences', { method: 'PATCH', body: { language: lang } }).catch(() => {})
      const plan = sp.get('plan')
      if (plan && /^[a-z0-9-]{2,30}$/.test(plan) && plan !== 'free') sessionStorage.setItem('vk_after_welcome', `/plans?plan=${plan}`)
    }
    router.replace(r.isNew ? '/welcome' : next)
  }

  const submit = async (e: React.FormEvent) => {
    e.preventDefault()
    setErr(null)
    setInfo(null)
    setBusy(true)
    try {
      const dev = deviceId()
      if (ticket) {
        await after(await api('auth/mfa/verify', { body: { ticket, code: mfaCode } }))
      } else if (mode === 'sign-up') {
        const r = await api('auth/sign-up', { body: { email, password, name, turnstileToken: token, deviceId: dev } })
        if (r.ok && r.isNew !== undefined) await after(r)
        else setInfo('Check your inbox to continue.')
      } else if (mode === 'sign-in' && method === 'password') {
        await after(await api('auth/sign-in', { body: { email, password, turnstileToken: token, deviceId: dev } }))
      } else if (mode === 'sign-in' && method === 'code' && !codeSent) {
        await api('auth/code/request', { body: { email, turnstileToken: token, deviceId: dev } })
        setCodeSent(true)
        setInfo(`We sent a 6-digit code to ${email}.`)
      } else if (mode === 'sign-in' && method === 'code') {
        await after(await api('auth/code/verify', { body: { email, code, deviceId: dev } }))
      } else if (mode === 'forgot') {
        await api('auth/password/forgot', { body: { email, turnstileToken: token } })
        setInfo('If that email has an account, a reset link is on its way.')
      } else if (mode === 'reset') {
        await after(await api('auth/password/reset', { body: { token: sp.get('token'), password, deviceId: dev } }))
      }
    } catch (e2) {
      setErr(e2 instanceof ApiError ? e2.message : 'Something went wrong.')
      setTsKey((k) => k + 1) // fresh Turnstile token for the retry
    } finally {
      setBusy(false)
    }
  }

  const needsTurnstile = !ticket && (mode === 'sign-up' || mode === 'forgot' || (mode === 'sign-in' && (method === 'password' || !codeSent)))
  const blockedByTurnstile = needsTurnstile && Boolean(cfg?.turnstileSiteKey) && !token
  const heading = ticket ? 'Two-step check' : { 'sign-in': 'Welcome back', 'sign-up': 'Create your account', forgot: 'Reset your password', reset: 'Choose a new password', verify: 'Confirm your email' }[mode]

  return (
    <main className="auth">
      <Art />
      <section className="auth-panel">
        <h2>{heading}</h2>
        {mode === 'verify' ? (
          <div className="col">
            {info && <p className="ok" data-testid="auth-info">{info}</p>}
            {err && <p className="err" data-testid="auth-error">{err}</p>}
            <a className="btn primary block" href="/dashboard">
              Go to my projects
            </a>
          </div>
        ) : (
          <form className="col" style={{ gap: 14 }} onSubmit={submit}>
            {!ticket && mode === 'sign-in' && cfg?.google && (
              <>
                <a className="btn google block" href={`/api/auth/google/start?next=${encodeURIComponent(next)}`} data-testid="google" data-help="Sign in with your Google account">
                  <GoogleG /> Continue with Google
                </a>
                <div className="divider">or</div>
              </>
            )}
            {!ticket && mode === 'sign-up' && cfg?.google && (
              <>
                <a className="btn google block" href="/api/auth/google/start?next=/welcome" data-testid="google">
                  <GoogleG /> Sign up with Google
                </a>
                <div className="divider">or with email</div>
              </>
            )}
            {!ticket && mode === 'sign-in' && (
              <div className="seg" role="group" aria-label="Sign-in method">
                <button type="button" aria-pressed={method === 'password'} onClick={() => setMethod('password')} data-testid="method-password">
                  Password
                </button>
                <button type="button" aria-pressed={method === 'code'} onClick={() => setMethod('code')} data-testid="method-code">
                  Email me a code
                </button>
              </div>
            )}
            {ticket ? (
              <div className="field">
                <label htmlFor="mfa">6-digit code from your authenticator app (or a recovery code)</label>
                <input id="mfa" className="input code" autoComplete="one-time-code" inputMode="text" value={mfaCode} onChange={(e) => setMfaCode(e.target.value)} autoFocus />
              </div>
            ) : (
              <>
                {mode === 'sign-up' && (
                  <div className="field">
                    <label htmlFor="name">Your name (optional)</label>
                    <input id="name" className="input" autoComplete="name" value={name} onChange={(e) => setName(e.target.value)} />
                  </div>
                )}
                {mode !== 'reset' && (
                  <div className="field">
                    <label htmlFor="email">Email</label>
                    <input id="email" className="input" type="email" autoComplete="email" required value={email} onChange={(e) => setEmail(e.target.value)} disabled={codeSent} />
                  </div>
                )}
                {((mode === 'sign-in' && method === 'password') || mode === 'sign-up' || mode === 'reset') && (
                  <div className="field">
                    <label htmlFor="password">{mode === 'sign-in' ? 'Password' : 'New password'}</label>
                    <input id="password" className="input" type="password" autoComplete={mode === 'sign-in' ? 'current-password' : 'new-password'} required minLength={mode === 'sign-in' ? 1 : 10} value={password} onChange={(e) => setPassword(e.target.value)} />
                    {mode !== 'sign-in' && <span className="hint">At least 10 characters. A short sentence you'll remember works best.</span>}
                  </div>
                )}
                {mode === 'sign-in' && method === 'code' && codeSent && (
                  <div className="field">
                    <label htmlFor="code">6-digit code</label>
                    <input id="code" className="input code" inputMode="numeric" autoComplete="one-time-code" maxLength={6} value={code} onChange={(e) => setCode(e.target.value.replace(/\D/g, ''))} autoFocus />
                    <button type="button" className="btn sm ghost" onClick={() => { setCodeSent(false); setCode('') }}>
                      Use a different email or resend
                    </button>
                  </div>
                )}
              </>
            )}
            {needsTurnstile && cfg && <Turnstile key={tsKey} siteKey={cfg.turnstileSiteKey} action={mode === 'forgot' ? 'reset' : mode === 'sign-up' ? 'sign-up' : method === 'code' ? 'email-code' : 'sign-in'} onToken={onToken} />}
            {err && <p className="err" role="alert" data-testid="auth-error">{err}</p>}
            {info && <p className="ok" data-testid="auth-info">{info}</p>}
            <button className="btn primary block" disabled={busy || blockedByTurnstile} data-testid="auth-submit">
              {busy ? 'Please wait…' : ticket ? 'Verify' : mode === 'sign-up' ? 'Create account' : mode === 'forgot' ? 'Send reset link' : mode === 'reset' ? 'Save and sign in' : method === 'code' ? (codeSent ? 'Sign in' : 'Send code') : 'Sign in'}
            </button>
            <div className="row wrap" style={{ justifyContent: 'space-between', fontSize: 14 }}>
              {mode === 'sign-in' && <a href="/sign-up">New here? Create an account</a>}
              {mode === 'sign-in' && <a href="/forgot-password">Forgot password?</a>}
              {mode !== 'sign-in' && <a href="/sign-in">Already have an account? Sign in</a>}
            </div>
            <p className="faint" style={{ fontSize: 12, margin: 0 }}>
              Protected by Cloudflare Turnstile. By continuing you agree to the Terms and Privacy Policy. Your data is never sold.
            </p>
          </form>
        )}
      </section>
    </main>
  )
}
