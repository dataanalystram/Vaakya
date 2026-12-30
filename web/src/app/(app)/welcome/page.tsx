'use client'
import React, { useState } from 'react'
import { useRouter } from 'next/navigation'
import { api } from '../_ui/api'
import { Logo, RequireAuth, useToast } from '../_ui/kit'

const AGE = [
  ['13-17', '13–17'],
  ['18-24', '18–24'],
  ['25-34', '25–34'],
  ['35-44', '35–44'],
  ['45-plus', '45+'],
  ['prefer-not', 'Rather not say'],
  ['under-13', 'Under 13'],
] as const
const GENDER = [
  ['woman', 'Woman'],
  ['man', 'Man'],
  ['non-binary', 'Non-binary'],
  ['self-describe', 'Let me describe'],
  ['prefer-not', 'Rather not say'],
] as const
const ROLE = [
  ['creator', 'Creator / influencer', '🎥'],
  ['editor', 'Video editor', '✂️'],
  ['agency', 'Agency', '🏢'],
  ['educator', 'Teacher / educator', '📚'],
  ['business', 'Business / brand', '🛍️'],
  ['student', 'Student', '🎒'],
  ['other', 'Something else', '✨'],
] as const
const MAKES = [
  ['reels-shorts', 'Reels & Shorts'],
  ['youtube-long', 'YouTube long-form'],
  ['podcasts', 'Podcasts'],
  ['courses', 'Courses & lessons'],
  ['ads', 'Ads'],
  ['vlogs', 'Vlogs'],
  ['music', 'Music'],
  ['other', 'Other'],
] as const
const LANGS = [
  ['hi', 'हिन्दी Hindi'],
  ['en', 'English'],
  ['bn', 'বাংলা Bengali'],
  ['mr', 'मराठी Marathi'],
  ['te', 'తెలుగు Telugu'],
  ['ta', 'தமிழ் Tamil'],
  ['gu', 'ગુજરાતી Gujarati'],
  ['kn', 'ಕನ್ನಡ Kannada'],
  ['ml', 'മലയാളം Malayalam'],
  ['pa', 'ਪੰਜਾਬੀ Punjabi'],
  ['or', 'ଓଡ଼ିଆ Odia'],
  ['as', 'অসমীয়া Assamese'],
  ['ur', 'اردو Urdu'],
  ['ne', 'नेपाली Nepali'],
] as const
const HEARD = [
  ['instagram', 'Instagram'],
  ['youtube', 'YouTube'],
  ['friend', 'A friend'],
  ['search', 'Search'],
  ['whatsapp', 'WhatsApp'],
  ['x-twitter', 'X / Twitter'],
  ['linkedin', 'LinkedIn'],
  ['other', 'Somewhere else'],
] as const
const FOLLOW = [
  ['under-1k', '< 1K'],
  ['1k-10k', '1K–10K'],
  ['10k-100k', '10K–100K'],
  ['100k-1m', '100K–1M'],
  ['1m-plus', '1M+'],
  ['prefer-not', 'Rather not say'],
] as const

function Tiles({ items, value, onPick, multi }: { items: readonly (readonly string[])[]; value: string | string[]; onPick: (v: string) => void; multi?: boolean }) {
  return (
    <div className="grid c3" style={{ gap: 10 }}>
      {items.map(([v, label, emoji]) => (
        <button key={v} type="button" className="tile" aria-pressed={multi ? (value as string[]).includes(v) : value === v} onClick={() => onPick(v)} data-testid={`opt-${v}`}>
          {emoji && <span style={{ fontSize: 22, display: 'block', marginBottom: 6 }}>{emoji}</span>}
          {label}
        </button>
      ))}
    </div>
  )
}

function Survey() {
  const router = useRouter()
  const toast = useToast()
  const [step, setStep] = useState(0)
  const [a, setA] = useState({ ageBand: '', gender: '', genderSelfDescribe: '', role: '', makes: [] as string[], languages: [] as string[], heardFrom: '', followerRange: '', consent: false, guardianConsent: false })
  const [saving, setSaving] = useState(false)
  const set = (k: keyof typeof a, v: unknown) => setA((x) => ({ ...x, [k]: v }))
  const toggle = (k: 'makes' | 'languages', v: string) => setA((x) => ({ ...x, [k]: x[k].includes(v) ? x[k].filter((y) => y !== v) : [...x[k], v] }))
  const steps = 5
  const minor = a.ageBand === '13-17'

  const save = async (skipAll = false) => {
    setSaving(true)
    try {
      const r = await api('me/profile', { method: 'PUT', body: skipAll ? { skip: true } : { ...a, completedSteps: step + 1 } })
      if (r.blocked) {
        toast(r.message, 'error')
        router.replace('/sign-in')
        return
      }
      if (r.guardianRequired) {
        toast('Saved without your answers — a parent or guardian needs to confirm first.', 'info')
      }
      router.replace('/settings/ai?welcome=1')
    } catch (e) {
      toast((e as Error).message, 'error')
    } finally {
      setSaving(false)
    }
  }

  const next = () => (step + 1 < steps ? setStep(step + 1) : save())

  return (
    <main className="page" style={{ maxWidth: 820, margin: '0 auto' }}>
      <div className="row" style={{ marginBottom: 28 }}>
        <Logo />
        <div className="spacer" />
        <button className="btn sm ghost" onClick={() => save(true)} data-testid="survey-skip-all" disabled={saving}>
          Skip all
        </button>
      </div>
      <div className="row" style={{ gap: 6, marginBottom: 18 }} aria-label={`Step ${step + 1} of ${steps}`}>
        {Array.from({ length: steps }, (_, i) => (
          <span key={i} style={{ height: 6, flex: 1, borderRadius: 9, background: i <= step ? 'var(--turmeric)' : 'var(--ink-3)' }} />
        ))}
      </div>

      {step === 0 && (
        <section className="col" style={{ gap: 18 }}>
          <h1>Hi! Let's make Vaakya yours.</h1>
          <p className="muted">Five quick taps, all optional. We use your answers only to pick better defaults for you and — for adults who agree — to count how many people like you use Vaakya (in groups of at least 10). We never sell or share them, and you can delete them any time in Settings.</p>
          <div className="label">How old are you?</div>
          <Tiles items={AGE} value={a.ageBand} onPick={(v) => set('ageBand', v)} />
          {a.ageBand === 'under-13' && <p className="err">Vaakya is for people aged 13 and over. If you continue, this account will be closed and nothing will be kept.</p>}
          {minor && (
            <label className="check card flat">
              <input type="checkbox" checked={a.guardianConsent} onChange={(e) => set('guardianConsent', e.target.checked)} data-testid="guardian" />
              <span>My parent or guardian has read this and agrees that Vaakya may keep my answers to personalise the app (never for advertising or analytics).</span>
            </label>
          )}
        </section>
      )}
      {step === 1 && (
        <section className="col" style={{ gap: 18 }}>
          <h1>What describes you best?</h1>
          <Tiles items={ROLE} value={a.role} onPick={(v) => set('role', v)} />
          <div className="label">Gender (optional)</div>
          <Tiles items={GENDER} value={a.gender} onPick={(v) => set('gender', v)} />
          {a.gender === 'self-describe' && <input className="input" maxLength={40} placeholder="In your words" value={a.genderSelfDescribe} onChange={(e) => set('genderSelfDescribe', e.target.value)} />}
        </section>
      )}
      {step === 2 && (
        <section className="col" style={{ gap: 18 }}>
          <h1>What do you make?</h1>
          <p className="muted">Pick as many as you like.</p>
          <Tiles items={MAKES} value={a.makes} onPick={(v) => toggle('makes', v)} multi />
          <div className="label">Followers (optional)</div>
          <Tiles items={FOLLOW} value={a.followerRange} onPick={(v) => set('followerRange', v)} />
        </section>
      )}
      {step === 3 && (
        <section className="col" style={{ gap: 18 }}>
          <h1>Which languages do you speak in your videos?</h1>
          <p className="muted">Your first pick becomes the default caption language.</p>
          <Tiles items={LANGS} value={a.languages} onPick={(v) => toggle('languages', v)} multi />
        </section>
      )}
      {step === 4 && (
        <section className="col" style={{ gap: 18 }}>
          <h1>How did you hear about us?</h1>
          <Tiles items={HEARD} value={a.heardFrom} onPick={(v) => set('heardFrom', v)} />
          <label className="check card flat" data-testid="consent-box">
            <input type="checkbox" checked={a.consent} onChange={(e) => set('consent', e.target.checked)} data-testid="consent" />
            <span>
              I agree that Vaakya may keep these answers to personalise my defaults{minor ? '' : ' and include them in anonymous counts (groups of 10 or more)'}. I can see, change or delete them any time in Settings. (Consent version 2026-12-23 · DPDP Act 2023 &amp; GDPR)
            </span>
          </label>
          {!a.consent && <p className="hint">Without this tick we won't store your answers — that's completely fine.</p>}
        </section>
      )}

      <div className="row" style={{ marginTop: 28 }}>
        {step > 0 && (
          <button className="btn" onClick={() => setStep(step - 1)} data-testid="survey-back">
            Back
          </button>
        )}
        <div className="spacer" />
        <button className="btn ghost" onClick={next} data-testid="survey-skip-step" disabled={saving}>
          Skip
        </button>
        <button className="btn primary" onClick={next} disabled={saving || (minor && step === 0 && false)} data-testid="survey-next">
          {step + 1 < steps ? 'Next' : saving ? 'Saving…' : 'Finish'}
        </button>
      </div>
    </main>
  )
}

export default function Page() {
  return (
    <RequireAuth>
      <Survey />
    </RequireAuth>
  )
}
