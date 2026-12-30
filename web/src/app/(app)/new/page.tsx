'use client'
import React, { useEffect, useRef, useState } from 'react'
import { useRouter } from 'next/navigation'
import { api, fmtBytes } from '../_ui/api'
import { I, Modal, RequireAuth, Shell, TourHost, useMe, useToast } from '../_ui/kit'
import { effective, LanguageAI, useRouting } from '../_ui/language-ai'
import { extractAudio, resumableUpload } from '../_ui/upload'
import { deviceKeyInfo, transcribeOnDevice } from '@/lib/device-key'
import { langByCode } from '@/lib/languages'
import { LanguagePicker } from '../_ui/lang-picker'

type Stage = 'idle' | 'working' | 'done' | 'error'

function NewProject() {
  const router = useRouter()
  const toast = useToast()
  const { me } = useMe()
  const prefs = me?.user?.preferences ?? {}
  const { view, reload: reloadRouting } = useRouting()
  const [file, setFile] = useState<File | null>(null)
  const [duration, setDuration] = useState<number | null>(null)
  const [title, setTitle] = useState('')
  const [lang, setLang] = useState<string>(typeof prefs.language === 'string' ? prefs.language : 'hi')
  const [script, setScript] = useState<'native' | 'roman' | 'both'>(prefs.script === 'roman' || prefs.script === 'both' ? prefs.script : 'native')
  const [trim, setTrim] = useState(false)
  const [aspect, setAspect] = useState<string>(prefs.defaultAspect || '9:16')
  const [stage, setStage] = useState<Stage>('idle')
  const [msg, setMsg] = useState('')
  const [audioPct, setAudioPct] = useState(0)
  const [videoPct, setVideoPct] = useState(0)
  const [pid, setPid] = useState<number | string | null>(null)
  const [showAI, setShowAI] = useState(false)
  const [drag, setDrag] = useState(false)
  const abort = useRef<AbortController | null>(null)
  const inputRef = useRef<HTMLInputElement>(null)
  const [summary, setSummary] = useState<any>(null)
  const [deviceKey, setDeviceKey] = useState<string | null>(null)
  const [useDevice, setUseDevice] = useState(false)
  const [premium, setPremium] = useState<{ available: boolean; multiplier: number } | null>(null)
  const [best, setBest] = useState(false)
  useEffect(() => {
    api('me/summary').then(setSummary).catch(() => {})
    api('engine/premium').then(setPremium).catch(() => {})
    deviceKeyInfo('elevenlabs')
      .then((i) => {
        setDeviceKey(i?.masked ?? null)
        setUseDevice(Boolean(i))
      })
      .catch(() => {})
  }, [])

  const l = langByCode(lang)
  const engine = view ? effective(view, lang || '*', 'transcribe') : null
  const engineName = useDevice ? 'ElevenLabs (this device)' : engine?.choice && engine.choice !== 'builtin' ? view?.providers.find((p) => p.id === engine.choice)?.name : view?.builtin[lang || '*']?.transcribe.label ?? 'Vaakya built-in'
  const romanChoice = view ? effective(view, lang || '*', 'transliterate_roman') : null
  const romanOk = !lang || l?.roman || (romanChoice && romanChoice.choice !== 'builtin')
  const ownKey = useDevice || Boolean(engine && engine.choice !== 'builtin')
  const minutesLeft = summary?.minutes?.seconds ?? null
  const short = !ownKey && duration && minutesLeft !== null && duration > minutesLeft

  const choose = (f: File | null | undefined) => {
    if (!f) return
    if (!/^(video|audio)\//.test(f.type) && !/\.(mp4|m4v|mov|mkv|webm|avi|mts|m2ts|3gp|mp3|m4a|aac|wav|flac|ogg|opus)$/i.test(f.name)) {
      toast('Pick a video or audio file.', 'error')
      return
    }
    setFile(f)
    setTitle((t) => t || f.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ').slice(0, 80))
    setDuration(null)
    const url = URL.createObjectURL(f)
    const v = document.createElement(f.type.startsWith('audio') ? 'audio' : 'video')
    v.preload = 'metadata'
    v.onloadedmetadata = () => {
      if (Number.isFinite(v.duration)) setDuration(v.duration)
      URL.revokeObjectURL(url)
    }
    v.onerror = () => URL.revokeObjectURL(url)
    v.src = url
  }

  const start = async () => {
    if (!file) return
    if (script !== 'native' && !romanOk) return toast('Roman script isn’t offered for this language yet.', 'error')
    setStage('working')
    abort.current = new AbortController()
    const signal = abort.current.signal
    try {
      let id = pid
      if (!id) {
        setMsg('Creating your project…')
        const r = await api('projects', { body: { title: title.trim() || 'Untitled', language: lang || null, script, autoTrim: trim, aspect, useOwnKey: ownKey && !useDevice, status: 'draft' } })
        id = r.doc.id
        setPid(id)
      }
      void api('me/preferences', { method: 'PATCH', body: { language: lang, script, defaultAspect: aspect } }).catch(() => {})
      // 1) light audio copy first → captions can start right away
      const audio = await extractAudio(file, setMsg)
      const videoUp = resumableUpload(file, { kind: 'video', signal, onProgress: (p) => setVideoPct(Math.round((p.sent / p.total) * 100)) })
      // Key on this device: the browser asks ElevenLabs itself; only the words go to Vaakya.
      let device: unknown = null
      if (useDevice) {
        setMsg('Transcribing with your ElevenLabs key, from this device…')
        const raw = await transcribeOnDevice(audio ?? file, (audio ?? file).name, lang || null, signal)
        device = { provider: 'elevenlabs', raw }
      }
      const transcribe = () =>
        api(`engine/projects/${id}/transcribe`, { method: 'POST', body: device ? { device_transcript: device } : { quality: best && premium?.available && !ownKey ? 'best' : 'standard' } }).catch((e) => toast(`Captions: ${(e as Error).message}`, 'error'))
      if (audio) {
        setMsg('Uploading the audio for captions…')
        const a = await resumableUpload(audio, { kind: 'audio', signal, onProgress: (p) => setAudioPct(Math.round((p.sent / p.total) * 100)) })
        await api(`projects/${id}`, { method: 'PATCH', body: { audioUpload: a.id } })
        setMsg('Captioning has started. Finishing the video upload…')
        await transcribe()
      } else setMsg('Uploading your video…')
      const v = await videoUp
      await api(`projects/${id}`, { method: 'PATCH', body: { upload: v.id } })
      if (!audio) {
        setMsg('Starting captions…')
        await transcribe()
      }
      setStage('done')
      setMsg('All uploaded. Opening the editor…')
      router.push(`/editor/${id}`)
    } catch (e) {
      if ((e as Error).name === 'AbortError') {
        setStage('idle')
        setMsg('Paused. Press “Resume upload” — we continue from where it stopped.')
      } else {
        setStage('error')
        setMsg((e as Error).message)
      }
    }
  }

  return (
    <Shell title="New project">
      <div className="page" style={{ maxWidth: 980 }}>
        <h1>Drop in a video.</h1>
        <p className="muted" style={{ marginTop: 0 }}>
          We caption it in the language it's spoken in — native script or Roman — and you polish it in the editor.
        </p>

        <div
          className={`drop${drag ? ' over' : ''}${file ? ' has' : ''}`}
          onDragOver={(e) => (e.preventDefault(), setDrag(true))}
          onDragLeave={() => setDrag(false)}
          onDrop={(e) => {
            e.preventDefault()
            setDrag(false)
            choose(e.dataTransfer.files?.[0])
          }}
          data-tour="drop"
        >
          <input ref={inputRef} type="file" accept="video/*,audio/*" hidden onChange={(e) => choose(e.target.files?.[0])} data-testid="file-input" />
          {file ? (
            <div className="row wrap" style={{ width: '100%' }}>
              <div className="thumb">{file.type.startsWith('audio') ? '♪' : '▶'}</div>
              <div className="grow">
                <b>{file.name}</b>
                <div className="faint" style={{ fontSize: 13 }}>
                  {fmtBytes(file.size)}
                  {duration ? ` · ${Math.floor(duration / 60)}:${String(Math.round(duration % 60)).padStart(2, '0')}` : ''}
                </div>
              </div>
              <button className="btn sm" onClick={() => inputRef.current?.click()} disabled={stage === 'working'} data-testid="change-file">
                Change file
              </button>
            </div>
          ) : (
            <button className="drop-cta" onClick={() => inputRef.current?.click()} data-testid="pick-file">
              <I.export width={28} height={28} />
              <b>Choose a video or audio file</b>
              <span className="faint">or drag it here · MP4, MOV, MKV, WebM, MP3, WAV… · large files resume if the connection drops</span>
            </button>
          )}
        </div>

        <div className="grid c2" style={{ marginTop: 18 }}>
          <div className="card col" style={{ gap: 14 }}>
            <div className="field">
              <label className="label" htmlFor="title">
                Project name
              </label>
              <input id="title" className="input" value={title} maxLength={80} onChange={(e) => setTitle(e.target.value)} placeholder="My video" data-testid="title" />
            </div>
            <div className="field" data-tour="lang">
              <span className="label">Spoken language</span>
              <LanguagePicker value={lang} onChange={setLang} />
            </div>
            <div className="field">
              <span className="label">Caption script</span>
              <div className="seg" role="group" aria-label="Caption script">
                {(['native', 'roman', 'both'] as const).map((s) => (
                  <button
                    key={s}
                    type="button"
                    aria-pressed={script === s}
                    disabled={s !== 'native' && !romanOk}
                    onClick={() => setScript(s)}
                    title={s !== 'native' && !romanOk ? 'Roman script isn’t offered for this language yet (or add your own AI provider for it)' : undefined}
                    data-testid={`script-${s}`}
                  >
                    {s === 'native' ? `Native${l ? ` · ${l.native}` : ''}` : s === 'roman' ? 'Roman · Hinglish style' : 'Both'}
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div className="card col" style={{ gap: 14 }}>
            <div className="field" data-tour="engine">
              <span className="label">Who captions it</span>
              <div className="row wrap">
                <span className={`chip ${ownKey ? 'on' : 'jade'}`} data-testid="engine-chip">
                  {ownKey ? <I.key width={14} height={14} /> : <I.spark width={14} height={14} />} {engineName ?? '…'}
                </span>
                <button className="btn sm ghost" onClick={() => setShowAI(true)} data-testid="change-engine" data-help="Pick built-in or your own AI provider for this language. Saved for next time.">
                  Change
                </button>
              </div>
              <span className="hint">{ownKey ? 'Runs on your own key — no Vaakya minutes used.' : 'Uses your minutes. One shared allowance for captions and Auto Trim.'}</span>
              {deviceKey && (
                <label className="row" style={{ gap: 8, marginTop: 8, fontSize: 14 }} data-testid="use-device-key">
                  <input type="checkbox" checked={useDevice} onChange={(e) => setUseDevice(e.target.checked)} />
                  Use my ElevenLabs key on this device ({deviceKey}). The key never leaves this browser.
                </label>
              )}
              {!ownKey && (
                <label className="row" style={{ gap: 8, marginTop: 8, fontSize: 14, opacity: premium?.available ? 1 : 0.55 }} data-testid="best-accuracy" title={premium?.available ? undefined : 'Coming soon'}>
                  <input type="checkbox" checked={best && Boolean(premium?.available)} disabled={!premium?.available} onChange={(e) => setBest(e.target.checked)} />
                  Best accuracy (ElevenLabs Scribe) — uses {premium?.multiplier ?? 2}× minutes.{!premium?.available && ' Coming soon.'}
                </label>
              )}
            </div>
            <label className="check">
              <input type="checkbox" checked={trim} onChange={(e) => setTrim(e.target.checked)} data-testid="auto-trim" />
              <span>
                <b>Auto Trim</b> — find long pauses, “umm”s and repeated takes. You review every cut.
              </span>
            </label>
            <div className="field">
              <label className="label" htmlFor="aspect">
                Canvas
              </label>
              <select id="aspect" className="select" value={aspect} onChange={(e) => setAspect(e.target.value)} data-testid="aspect">
                <option value="9:16">9:16 · Reels, Shorts</option>
                <option value="1:1">1:1 · Square</option>
                <option value="4:5">4:5 · Feed</option>
                <option value="16:9">16:9 · YouTube</option>
                <option value="original">Original size</option>
              </select>
            </div>
          </div>
        </div>

        {short && (
          <p className="err" style={{ marginTop: 14 }}>
            This video is {Math.ceil(duration! / 60)} min and you have {Math.floor(minutesLeft / 60)} min left. Captions stop where your minutes run out — <a href="/plans">get more minutes</a> or use your own AI key.
          </p>
        )}

        <div className="row wrap" style={{ marginTop: 18 }}>
          <button className="btn primary" disabled={!file || stage === 'working'} onClick={() => void start()} data-testid="start" data-tour="start">
            {stage === 'working' ? 'Working…' : pid && stage !== 'done' ? 'Resume upload' : 'Upload & caption'}
          </button>
          {stage === 'working' && (
            <button className="btn" onClick={() => abort.current?.abort()} data-testid="pause">
              Pause
            </button>
          )}
          {pid && (
            <a className="btn ghost" href={`/editor/${pid}`} data-testid="open-editor">
              Open editor
            </a>
          )}
        </div>
        {(stage !== 'idle' || msg) && (
          <div className="card flat col" style={{ marginTop: 14, gap: 8 }} data-testid="progress">
            <span className={stage === 'error' ? 'err' : 'muted'}>{msg}</span>
            <div className="meter">
              <div className="row">
                <span className="grow">Audio for captions</span>
                <b>{audioPct}%</b>
              </div>
              <div className="bar">
                <span style={{ width: `${audioPct}%` }} />
              </div>
            </div>
            <div className="meter">
              <div className="row">
                <span className="grow">Video</span>
                <b>{videoPct}%</b>
              </div>
              <div className="bar">
                <span style={{ width: `${videoPct}%` }} />
              </div>
            </div>
          </div>
        )}
      </div>
      {showAI && (
        <Modal title="Language & AI" onClose={() => (setShowAI(false), void reloadRouting())} wide>
          <p className="muted" style={{ marginTop: 0 }}>
            For {l ? l.name : 'auto-detected languages'}: choose who transcribes, writes Roman script and translates. Saved to your profile right away.
          </p>
          <LanguageAI languages={[lang || '*']} compact onChange={() => void reloadRouting()} />
        </Modal>
      )}
    </Shell>
  )
}

const STEPS = [
  { sel: '[data-tour="drop"]', title: 'Your video', body: 'Drop any video or audio. Big files upload in parts and resume if your connection drops.' },
  { sel: '[data-tour="lang"]', title: 'Pick the language', body: '22 Indian languages and 60+ world languages. Auto-detect works too.' },
  { sel: '[data-tour="engine"]', title: 'Built-in or your own AI', body: 'Captions run on Vaakya, or on your own provider for this language — switch any time.' },
  { sel: '[data-tour="start"]', title: 'Go', body: 'We send a light audio copy first, so captions start before the video finishes uploading.' },
]

function WithTour() {
  const { me } = useMe()
  return (
    <TourHost steps={STEPS} autoStart={!me?.user?.tourDone}>
      <NewProject />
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
