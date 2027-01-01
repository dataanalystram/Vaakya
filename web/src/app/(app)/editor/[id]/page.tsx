'use client'
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useParams, useRouter, useSearchParams } from 'next/navigation'
import { api, download, fmtTime } from '../../_ui/api'
import { HelpButton, I, Modal, MinutesPill, RequireAuth, SearchPalette, TourHost, useAction, useMe, useToast } from '../../_ui/kit'
import { LanguageAI } from '../../_ui/language-ai'
import { LanguagePicker } from '../../_ui/lang-picker'
import { resumableUpload } from '../../_ui/upload'
import { layout, normalizeTimeline, REASON, splitAt, toLines, uid, type Clip, type Timeline, type Track, type Word } from '../../_ui/editor-model'
import { langByCode } from '@/lib/languages'
import { retimeRange } from '../../_ui/retime'

type Project = Record<string, any> & { id: number | string; title: string }
type Tool = 'captions' | 'style' | 'font' | 'text' | 'music' | 'trim' | 'ai' | 'canvas'
const TOOLS: { id: Tool; label: string; icon: (p: React.SVGProps<SVGSVGElement>) => React.ReactElement; help: string }[] = [
  { id: 'captions', label: 'Captions', icon: I.captions, help: 'Edit words and timing' },
  { id: 'style', label: 'Styles', icon: I.style, help: 'Caption style gallery' },
  { id: 'font', label: 'Font', icon: I.font, help: 'Pick a font' },
  { id: 'trim', label: 'Auto Trim', icon: I.trim, help: 'Review every cut: pauses, fillers, repeats' },
  { id: 'music', label: 'Music', icon: I.music, help: 'Library tracks or your own' },
  { id: 'text', label: 'Text', icon: I.text, help: 'Titles and text overlays' },
  { id: 'ai', label: 'Language', icon: I.spark, help: 'Language & AI: who transcribes, Romanises, translates' },
  { id: 'canvas', label: 'Canvas', icon: I.canvas, help: 'Aspect ratio and background' },
]
const ASPECT: Record<string, number> = { '9:16': 9 / 16, '1:1': 1, '4:5': 4 / 5, '16:9': 16 / 9 }

function Editor() {
  const [safeGuide, setSafeGuide] = useState(false)
  const { id } = useParams<{ id: string }>()
  const sp = useSearchParams()
  const router = useRouter()
  const toast = useToast()
  const { me } = useMe()
  const { busy, run } = useAction()
  const [p, setP] = useState<Project | null>(null)
  const [loadErr, setLoadErr] = useState<string | null>(null)
  const [words, setWords] = useState<Word[]>([])
  const [history, setHistory] = useState<Word[][]>([])
  const [tl, setTl] = useState<Timeline | null>(null)
  const [tool, setTool] = useState<Tool>((sp.get('tool') as Tool) || 'captions')
  const [t, setT] = useState(0)
  const [playing, setPlaying] = useState(false)
  const [mediaDur, setMediaDur] = useState(0)
  const [selWord, setSelWord] = useState<number | null>(null)
  const [selClip, setSelClip] = useState<{ lane: number; id: string } | null>(null)
  const [romanView, setRomanView] = useState<string[] | null>(null)
  const [exportOpen, setExportOpen] = useState(sp.get('tool') === 'export')
  const [search, setSearch] = useState(false)
  const [zoom, setZoom] = useState(60)
  const [exactPng, setExactPng] = useState<string | null>(null)
  const videoRef = useRef<HTMLVideoElement>(null)
  const clock = useRef<{ base: number; at: number } | null>(null)
  const saveWordsT = useRef<ReturnType<typeof setTimeout> | null>(null)
  const saveTlT = useRef<ReturnType<typeof setTimeout> | null>(null)

  const load = useCallback(async () => {
    try {
      const d = await api<Project>(`projects/${id}?depth=1`)
      setP(d)
      const w = ((d.words ?? d.transcript?.words ?? []) as Word[]).filter((x) => x && typeof x.text === 'string')
      setWords(w)
      const up = typeof d.upload === 'object' ? d.upload : null
      setTl(normalizeTimeline(d.timeline, { aspect: d.aspect, background: d.background, videoSrc: up?.status === 'complete' ? up.enginePath : null }))
      return d
    } catch (e) {
      setLoadErr((e as Error).message)
    }
  }, [id])
  useEffect(() => {
    void load()
  }, [load])
  useEffect(() => {
    const tq = sp.get('tool')
    if (tq === 'export') setExportOpen(true)
    else if (tq && TOOLS.some((x) => x.id === tq)) setTool(tq as Tool)
  }, [sp])

  // poll the caption job while it runs
  const status = p?.status as string | undefined
  useEffect(() => {
    if (status !== 'queued' && status !== 'processing') return
    const h = setInterval(async () => {
      try {
        const s = await api(`engine/projects/${id}/sync`, { method: 'POST' })
        if (s.status === 'done' || s.status === 'failed') {
          await load()
          toast(s.status === 'done' ? 'Captions are ready' : `Captioning failed: ${s.error ?? ''}`, s.status === 'done' ? 'success' : 'error')
        }
      } catch {}
    }, 3000)
    return () => clearInterval(h)
  }, [status, id, load, toast])

  // ---------------- media + clock
  const hasVideo = Boolean(p && ((typeof p.upload === 'object' && p.upload?.status === 'complete') || p.media))
  const hasAudioOnly = Boolean(p && !hasVideo && typeof p.audioUpload === 'object' && p.audioUpload?.status === 'complete')
  const srcUrl = hasVideo ? `/api/engine/projects/${id}/source` : hasAudioOnly ? `/api/engine/projects/${id}/source?track=audio` : null
  const wordsEnd = words.length ? words[words.length - 1].end + 0.5 : 0
  const duration = Math.max(mediaDur, Number(p?.durationSec || 0), wordsEnd, 5)
  const cuts = useMemo(() => ((p?.trimPlan?.cuts ?? []) as { id: number; start: number; end: number; reason: string; detail: string; active: boolean; words: number[] }[]), [p])

  useEffect(() => {
    let raf = 0
    const tick = () => {
      const v = videoRef.current
      let now = t
      if (v && srcUrl) now = v.currentTime
      else if (clock.current) now = clock.current.base + (performance.now() - clock.current.at) / 1000
      // preview skips active Auto Trim cuts
      const c = cuts.find((x) => x.active && now >= x.start && now < x.end - 0.02)
      if (c && playing) {
        now = c.end
        if (v && srcUrl) v.currentTime = c.end
        else if (clock.current) clock.current = { base: c.end, at: performance.now() }
      }
      if (now >= duration && playing) {
        setPlaying(false)
        v?.pause()
        clock.current = null
      }
      setT(now)
      raf = requestAnimationFrame(tick)
    }
    if (playing) raf = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(raf)
  }, [playing, srcUrl, cuts, duration]) // eslint-disable-line react-hooks/exhaustive-deps

  const seek = (s: number) => {
    const x = Math.max(0, Math.min(duration, s))
    setT(x)
    if (videoRef.current && srcUrl) videoRef.current.currentTime = x
    if (clock.current) clock.current = { base: x, at: performance.now() }
  }
  const toggle = () => {
    const v = videoRef.current
    if (playing) {
      v?.pause()
      clock.current = null
      setPlaying(false)
    } else {
      if (v && srcUrl) void v.play().catch(() => toast('This file can’t play in your browser. Captions and export still work.', 'error'))
      else clock.current = { base: t >= duration ? 0 : t, at: performance.now() }
      setPlaying(true)
    }
  }
  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return
      if (e.code === 'Space') {
        e.preventDefault()
        toggle()
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setSearch(true)
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault()
        undo()
      }
    }
    window.addEventListener('keydown', k)
    return () => window.removeEventListener('keydown', k)
  })

  // ---------------- saving
  const patch = useCallback((data: Record<string, unknown>) => api(`projects/${id}`, { method: 'PATCH', body: data }).then((r) => (setP((x) => (x ? { ...x, ...r.doc, upload: x.upload, audioUpload: x.audioUpload } : x)), r)), [id])
  const commitWords = (next: Word[], record = true) => {
    if (record) setHistory((h) => [...h.slice(-49), words])
    setWords(next)
    setRomanView(null)
    if (saveWordsT.current) clearTimeout(saveWordsT.current)
    saveWordsT.current = setTimeout(() => void patch({ words: next }).catch((e) => toast(`Not saved: ${(e as Error).message}`, 'error')), 500)
  }
  const undo = () => {
    const prev = history[history.length - 1]
    if (!prev) return
    setHistory((h) => h.slice(0, -1))
    commitWords(prev, false)
  }
  const commitTl = (next: Timeline) => {
    setTl(next)
    if (saveTlT.current) clearTimeout(saveTlT.current)
    saveTlT.current = setTimeout(() => void patch({ timeline: next }).catch((e) => toast(`Not saved: ${(e as Error).message}`, 'error')), 500)
  }

  // ---------------- captions overlay
  const lines = useMemo(() => toLines(words), [words])
  const line = lines.find((l) => t >= l.start - 0.05 && t <= l.end + 0.25) ?? (!playing && lines[0] && t < lines[0].start ? lines[0] : undefined)
  const activeIdx = words.findIndex((w) => t >= w.start && t < w.end)
  const shown = (i: number) => (romanView ? romanView[i] ?? words[i].text : words[i].text)
  const exact = async () => {
    if (!p) return
    const r = await fetch('/api/engine/preview', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ preset: p.stylePreset || 'plain-speak', overrides: p.styleOverrides ?? null, words: words.map((w, i) => ({ ...w, text: shown(i) })), t: Math.max(t, words[0]?.start ?? 0) + 0.05, width: 360, height: Math.round(360 / (ASPECT[tl?.aspect ?? '9:16'] ?? 9 / 16)) }) })
    if (!r.ok) throw new Error((await r.json().catch(() => ({}))).error ?? 'Preview failed')
    setExactPng(URL.createObjectURL(await r.blob()))
  }

  if (loadErr) return <div className="page err">{loadErr} — <a href="/dashboard">back to Home</a></div>
  if (!p || !tl) return <div className="page muted">Opening the editor…</div>
  const ratio = tl.aspect === 'original' ? (p.upload?.probe?.width && p.upload?.probe?.height ? p.upload.probe.width / p.upload.probe.height : 9 / 16) : ASPECT[tl.aspect] ?? 9 / 16
  const lang = langByCode(p.language)
  const captioning = status === 'queued' || status === 'processing'

  return (
    <div className="editor">
      <header className="ed-top">
        <a className="btn icon sm ghost" href="/dashboard" aria-label="Back to Home" data-help="Back to your projects">
          <I.back width={18} height={18} />
        </a>
        <input className="title" defaultValue={p.title} aria-label="Project name" maxLength={80} onBlur={(e) => e.target.value.trim() && e.target.value !== p.title && void patch({ title: e.target.value.trim() }).then(() => toast('Renamed', 'success'))} data-testid="ed-title" />
        <span className="ed-status faint hide-m" data-testid="ed-status">
          {captioning ? 'Captioning…' : status === 'failed' ? 'Needs attention' : words.length ? `${words.length} words · ${lang?.name ?? 'auto'}` : 'No captions yet'}
        </span>
        <div className="spacer" />
        <button className="btn sm ghost" onClick={undo} disabled={!history.length} data-testid="undo" data-help="Undo the last caption edit (Ctrl Z)">
          <I.undo width={16} height={16} /> <span className="hide-m">Undo</span>
        </button>
        <button className="btn sm" aria-current={tool === 'ai' ? 'page' : undefined} onClick={() => setTool('ai')} data-testid="open-ai" data-help="Language & AI: switch providers per language">
          <I.spark width={16} height={16} /> <span className="hide-m">Language &amp; AI</span>
        </button>
        <button className="btn sm hide-m" onClick={() => setSearch(true)} data-help="Search tools, styles and fonts (Ctrl K)">
          <I.search width={16} height={16} />
        </button>
        <span className="hide-m">
          <MinutesPill />
        </span>
        <HelpButton />
        <button className="btn primary sm" onClick={() => setExportOpen(true)} data-testid="open-export" data-tour="export" data-help="Export video or subtitles">
          <I.export width={16} height={16} /> Export
        </button>
      </header>

      <div className="ed-body">
        <nav className="rail" aria-label="Tools" data-tour="rail">
          {TOOLS.map((x) => (
            <button key={x.id} aria-pressed={tool === x.id} onClick={() => setTool(x.id)} data-help={x.help} data-testid={`tool-${x.id}`}>
              <x.icon /> {x.label}
            </button>
          ))}
        </nav>

        <section className="stage" data-tour="stage">
          <div className="frame" style={{ aspectRatio: String(ratio), height: '100%', background: tl.background }}>
            {srcUrl && hasVideo ? (
              <video ref={videoRef} src={srcUrl} playsInline preload="metadata" onLoadedMetadata={(e) => setMediaDur(e.currentTarget.duration || 0)} onEnded={() => setPlaying(false)} onClick={toggle} data-testid="player" />
            ) : (
              <div className="ph">
                <div>
                  {hasAudioOnly && <audio ref={videoRef as unknown as React.RefObject<HTMLAudioElement>} src={srcUrl!} preload="metadata" onLoadedMetadata={(e) => setMediaDur(e.currentTarget.duration || 0)} />}
                  <b>{hasAudioOnly ? 'Audio only for now' : 'Video not uploaded yet'}</b>
                  <div className="faint" style={{ fontSize: 13 }}>
                    {hasAudioOnly ? 'The video is still uploading — captions play over this canvas.' : 'Captions preview over this canvas. '}
                    {!hasAudioOnly && (
                      <a href="/new" style={{ pointerEvents: 'auto' }}>
                        Upload a video
                      </a>
                    )}
                  </div>
                </div>
              </div>
            )}
            {exactPng ? (
              <>
                <img className="cap-img" src={exactPng} alt="Exact caption render" data-testid="exact-preview" />
                <span className="chip on preview-badge">Exact render at {fmtTime(t)}</span>
              </>
            ) : (
              line && (
                <div
                  className="cap-live"
                  style={{
                    ...(typeof (p.styleOverrides as any)?.position?.y === 'number' ? { top: `${(p.styleOverrides as any).position.y * 100}%`, bottom: 'auto', transform: 'translateY(-50%)' } : { bottom: '18%' }),
                    fontFamily: p.font ? `'${p.font}', var(--sans)` : undefined,
                    color: (p.styleOverrides as any)?.fill?.color ?? undefined,
                  }}
                  data-testid="cap-overlay"
                >
                  {line.idx.map((i) => (
                    <React.Fragment key={i}>
                      {i === activeIdx ? <b style={{ color: (p.styleOverrides as any)?.active?.color ?? undefined }}>{shown(i)}</b> : shown(i)}{' '}
                    </React.Fragment>
                  ))}
                </div>
              )
            )}
            {safeGuide && (
              // Reels / Shorts safe area: the app UI covers the top ~10 %, the bottom ~20 % and the right-hand buttons
              <div aria-hidden style={{ position: 'absolute', left: '6%', right: '14%', top: '10%', bottom: '20%', border: '1.5px dashed rgba(255,212,0,.8)', borderRadius: 6, pointerEvents: 'none' }} data-testid="safe-zone-guide" />
            )}
            <button className="chip" style={{ position: 'absolute', top: 8, right: 8, fontSize: 11, opacity: 0.85 }} aria-pressed={safeGuide} onClick={() => setSafeGuide((v) => !v)} title="Show where Reels, Shorts and TikTok buttons cover the video" data-testid="safe-zone-toggle">
              Safe zone
            </button>
          </div>
        </section>

        <aside className="panel" aria-label="Tool panel" data-tour="panel">
          {tool === 'captions' && (
            <CaptionsPanel
              p={p}
              words={words}
              lines={lines}
              activeIdx={activeIdx}
              sel={selWord}
              setSel={setSelWord}
              seek={seek}
              commit={commitWords}
              romanView={romanView}
              setRomanView={setRomanView}
              captioning={captioning}
              busy={busy}
              run={run}
              reload={load}
            />
          )}
          {tool === 'style' && <StylePanel p={p} patch={patch} words={words} />}
          {tool === 'font' && <FontPanel p={p} patch={patch} />}
          {tool === 'trim' && <TrimPanel p={p} cuts={cuts} words={words} seek={seek} setP={setP} run={run} busy={busy} />}
          {tool === 'music' && <MusicPanel tl={tl} commit={commitTl} t={t} duration={duration} />}
          {tool === 'text' && <TextPanel tl={tl} commit={commitTl} t={t} sel={selClip} setSel={setSelClip} />}
          {tool === 'ai' && <AiPanel p={p} patch={patch} run={run} busy={busy} reload={load} />}
          {tool === 'canvas' && <CanvasPanel tl={tl} commit={commitTl} patch={patch} />}
        </aside>
      </div>

      <div className="mobile-tabs" role="tablist" aria-label="Tools">
        {TOOLS.map((x) => (
          <button key={x.id} className={`btn sm${tool === x.id ? ' primary' : ''}`} onClick={() => setTool(x.id)} data-testid={`mtool-${x.id}`}>
            <x.icon width={14} height={14} /> {x.label}
          </button>
        ))}
      </div>

      <div className="ed-bottom">
        <div className="transport">
          <button className="btn icon sm" onClick={toggle} aria-label={playing ? 'Pause' : 'Play'} data-testid="play" data-help="Play / pause (Space)">
            {playing ? <I.pause width={16} height={16} /> : <I.play width={16} height={16} />}
          </button>
          <span className="tc" data-testid="timecode">
            {fmtTime(t)} / {fmtTime(duration)}
          </span>
          <button className="btn sm ghost" onClick={() => run('exact', exact)} disabled={!words.length || busy !== null} data-testid="exact" data-help={words.length ? 'Render this frame exactly as the export will look' : 'Add captions first'}>
            Exact preview
          </button>
          {exactPng && (
            <button className="btn sm ghost" onClick={() => setExactPng(null)} data-testid="live-preview">
              Back to live
            </button>
          )}
          <div className="spacer" />
          <label className="row hide-m" style={{ gap: 6 }}>
            <span className="faint" style={{ fontSize: 12 }}>
              Zoom
            </span>
            <input type="range" className="range" min={20} max={200} value={zoom} onChange={(e) => setZoom(Number(e.target.value))} style={{ width: 110 }} aria-label="Timeline zoom" />
          </label>
        </div>
        <TimelineView tl={tl} commit={commitTl} t={t} seek={seek} zoom={zoom} duration={duration} mediaDur={mediaDur || Number(p.durationSec || 0) || duration} lines={lines} words={words} cuts={cuts} sel={selClip} setSel={setSelClip} />
      </div>

      {exportOpen && <ExportDialog p={p} words={words} onClose={() => (setExportOpen(false), router.replace(`/editor/${id}`))} />}
      {search && <SearchPalette onClose={() => setSearch(false)} />}
    </div>
  )
}

// =====================================================================================================
type RunFn = <T>(name: string, fn: () => Promise<T>, okText?: string) => Promise<T | undefined>

function CaptionsPanel(props: {
  p: Project
  words: Word[]
  lines: { start: number; end: number; idx: number[] }[]
  activeIdx: number
  sel: number | null
  setSel: (i: number | null) => void
  seek: (s: number) => void
  commit: (w: Word[]) => void
  romanView: string[] | null
  setRomanView: (v: string[] | null) => void
  captioning: boolean
  busy: string | null
  run: RunFn
  reload: () => Promise<unknown>
}) {
  const { p, words, lines, activeIdx, sel, setSel, seek, commit, romanView, setRomanView, captioning, busy, run } = props
  const [editing, setEditing] = useState<number | null>(null)
  const cancelEdit = useRef(false)
  const [editLine, setEditLine] = useState<{ li: number; text: string } | null>(null)
  /** Replace one caption line's text and re-time it: untouched words keep their times. */
  const retimeLine = (l: { idx: number[] }, text: string) => {
    const first = l.idx[0]
    const last = l.idx[l.idx.length - 1]
    if (text.trim().split(/\s+/).join(' ') === l.idx.map((k) => words[k].text).join(' ')) return
    commit(retimeRange(words, first, last + 1, text) as Word[])
    setSel(null)
  }
  const lang = langByCode(p.language)
  const romanOk = !p.language || lang?.roman
  const w = sel !== null ? words[sel] : null
  const setW = (i: number, patch: Partial<Word>) => commit(words.map((x, k) => (k === i ? { ...x, ...patch } : x)))
  const transcribe = () =>
    run('transcribe', async () => {
      await api(`engine/projects/${p.id}/transcribe`, { method: 'POST' })
      await props.reload()
    }, 'Captioning started')

  return (
    <>
      <div className="row">
        <h4 className="grow">Captions</h4>
        <div className="seg" role="group" aria-label="Script">
          <button aria-pressed={!romanView} onClick={() => setRomanView(null)} data-testid="view-native">
            {lang ? lang.native : 'Native'}
          </button>
          <button
            aria-pressed={Boolean(romanView)}
            disabled={!romanOk || !words.length || busy !== null}
            title={!romanOk ? 'Roman script isn’t offered for this language yet' : undefined}
            onClick={() =>
              run('roman', async () => {
                const r = await api('engine/romanize', { body: { text: words.map((x) => x.text).join('\n'), lang: p.language || 'hi' } })
                const parts = String(r.text).split('\n')
                setRomanView(parts.length === words.length ? parts : words.map((x) => x.text))
              })
            }
            data-testid="view-roman"
          >
            Roman
          </button>
        </div>
      </div>
      {romanView && <p className="hint" style={{ margin: 0 }}>Previewing Roman script. Edits are made in the native words; export can use either.</p>}

      {!words.length && (
        <div className="card flat col" style={{ alignItems: 'flex-start' }}>
          {captioning ? (
            <>
              <b>Captioning…</b>
              <span className="muted" style={{ fontSize: 13 }}>
                This usually takes under a minute. You can keep editing the timeline.
              </span>
            </>
          ) : (
            <>
              <b>{p.status === 'failed' ? 'Captioning didn’t finish' : 'No captions yet'}</b>
              {p.error && <span className="err">{p.error}</span>}
              <button className="btn primary sm" onClick={() => void transcribe()} disabled={busy !== null || !(p.upload || p.audioUpload || p.media)} title={!(p.upload || p.audioUpload || p.media) ? 'Upload a video first' : undefined} data-testid="generate">
                Generate captions
              </button>
            </>
          )}
        </div>
      )}

      {w && sel !== null && (
        <div className="card flat col" style={{ gap: 8, padding: 12 }} data-testid="word-inspector">
          <div className="row">
            <b className="grow">“{w.text}”</b>
            <button className="btn sm icon danger" aria-label="Delete word" onClick={() => (commit(words.filter((_, k) => k !== sel)), setSel(null))} data-testid="word-delete" data-help="Delete this word">
              <I.trash width={14} height={14} />
            </button>
          </div>
          <div className="kv">
            <span>Starts</span>
            <span className="row">
              <button className="btn sm ghost" onClick={() => setW(sel, { start: Math.max(0, +(w.start - 0.05).toFixed(3)) })} data-testid="start-minus">
                −0.05
              </button>
              <span className="tc">{fmtTime(w.start)}</span>
              <button className="btn sm ghost" onClick={() => setW(sel, { start: Math.min(w.end - 0.02, +(w.start + 0.05).toFixed(3)) })} data-testid="start-plus">
                +0.05
              </button>
            </span>
            <span>Ends</span>
            <span className="row">
              <button className="btn sm ghost" onClick={() => setW(sel, { end: Math.max(w.start + 0.02, +(w.end - 0.05).toFixed(3)) })} data-testid="end-minus">
                −0.05
              </button>
              <span className="tc">{fmtTime(w.end)}</span>
              <button className="btn sm ghost" onClick={() => setW(sel, { end: +(w.end + 0.05).toFixed(3) })} data-testid="end-plus">
                +0.05
              </button>
            </span>
          </div>
          <div className="row wrap">
            <button className="btn sm" onClick={() => (commit([...words.slice(0, sel + 1), { text: '…', start: w.end, end: w.end + 0.3 }, ...words.slice(sel + 1)]), setEditing(sel + 1), setSel(sel + 1))} data-testid="word-insert">
              Add word after
            </button>
            {sel + 1 < words.length && (
              <button className="btn sm" onClick={() => commit([...words.slice(0, sel), { text: `${w.text} ${words[sel + 1].text}`, start: w.start, end: words[sel + 1].end }, ...words.slice(sel + 2)])} data-testid="word-merge">
                Merge with next
              </button>
            )}
          </div>
        </div>
      )}

      <div className="col" style={{ gap: 4 }} data-testid="caption-lines">
        {lines.map((l, li) => (
          <div className="seg-line" key={li}>
            <div className="t row" style={{ gap: 4, alignItems: 'center' }}>
              <button className="btn sm ghost" style={{ height: 22, padding: '0 6px' }} onClick={() => seek(l.start)}>
                {fmtTime(l.start)}
              </button>
              {editLine?.li !== li && (
                <button
                  className="btn sm ghost"
                  style={{ height: 22, padding: '0 6px' }}
                  onClick={() => (setEditing(null), setEditLine({ li, text: l.idx.map((k) => words[k].text).join(' ') }))}
                  aria-label="Edit line text"
                  data-testid="line-edit"
                  data-help="Edit the whole line; timings adapt to your words"
                >
                  Edit
                </button>
              )}
            </div>
            {editLine?.li === li ? (
              <div className="col" style={{ gap: 4 }}>
                <textarea
                  autoFocus
                  rows={2}
                  value={editLine.text}
                  onChange={(e) => setEditLine({ li, text: e.target.value })}
                  onKeyDown={(e) => {
                    if (e.key === 'Escape') {
                      e.preventDefault()
                      setEditLine(null)
                    }
                    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
                      e.preventDefault()
                      retimeLine(l, editLine.text)
                      setEditLine(null)
                    }
                  }}
                  aria-label="Line text"
                  data-testid="line-input"
                  style={{ width: '100%', resize: 'vertical' }}
                />
                <div className="row" style={{ gap: 4 }}>
                  <button className="btn sm primary" onClick={() => (retimeLine(l, editLine.text), setEditLine(null))} data-testid="line-save">
                    Save
                  </button>
                  <button className="btn sm ghost" onClick={() => setEditLine(null)} data-testid="line-cancel">
                    Cancel
                  </button>
                </div>
              </div>
            ) : (
            <div className="cap-words">
              {l.idx.map((i) => (
                <span
                  key={i}
                  className={`wchip${i === activeIdx ? ' active' : ''}${i === sel ? ' sel' : ''}${(p.trimPlan?.cuts ?? []).some((c: { active: boolean; words: number[] }) => c.active && c.words?.includes(i)) ? ' cut' : ''}`}
                  onClick={() => (setSel(i), seek(words[i].start))}
                  onDoubleClick={() => setEditing(i)}
                  data-testid="word"
                >
                  {editing === i ? (
                    <input
                      autoFocus
                      defaultValue={words[i].text}
                      size={Math.max(3, words[i].text.length)}
                      onBlur={(e) => {
                        const v = e.target.value.trim()
                        setEditing(null)
                        if (cancelEdit.current) return void (cancelEdit.current = false)
                        if (v === words[i].text) return
                        // Several words typed into one chip split it; empty deletes it. The line is re-timed.
                        retimeLine(l, l.idx.map((k) => (k === i ? v : words[k].text)).join(' '))
                      }}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter') (e.target as HTMLInputElement).blur()
                        if (e.key === 'Escape') {
                          cancelEdit.current = true
                          ;(e.target as HTMLInputElement).blur()
                        }
                      }}
                      data-testid="word-input"
                    />
                  ) : romanView ? (
                    romanView[i] ?? words[i].text
                  ) : (
                    words[i].text
                  )}
                </span>
              ))}
            </div>
            )}
          </div>
        ))}
      </div>
      {words.length > 0 && <p className="hint">Click a word to select it, double-click to fix it (type several words to split one), or Edit a whole line; timings adapt. Timing nudges are in 50 ms steps.</p>}
    </>
  )
}

// -----------------------------------------------------------------------------------------------------
function StylePanel({ p, patch, words }: { p: Project; patch: (d: Record<string, unknown>) => Promise<unknown>; words: Word[] }) {
  const { me, reload } = useMe()
  const toast = useToast()
  const [q, setQ] = useState('')
  const [group, setGroup] = useState<string>('')
  const [data, setData] = useState<{ styles: any[]; groups: any[] } | null>(null)
  const [err, setErr] = useState<string | null>(null)
  const favs: string[] = me?.user?.preferences?.favouriteStyles ?? []
  useEffect(() => {
    const h = setTimeout(() => api(`engine/styles?q=${encodeURIComponent(q)}`).then((d) => (setData(d), setErr(null))).catch((e) => setErr((e as Error).message)), 180)
    return () => clearTimeout(h)
  }, [q])
  const list = (data?.styles ?? []).filter((s) => !group || (group === 'fav' ? favs.includes(s.id) : s.group === group))
  void words
  return (
    <>
      <h4>Caption styles</h4>
      <input className="input" placeholder={`Search ${data?.styles?.length ?? ''} styles — bold, retro, Hinglish…`} value={q} onChange={(e) => setQ(e.target.value)} data-testid="style-search" />
      <div className="words" style={{ gap: 6 }}>
        <button className={`chip${!group ? ' on' : ''}`} onClick={() => setGroup('')}>
          All
        </button>
        <button className={`chip${group === 'fav' ? ' on' : ''}`} onClick={() => setGroup('fav')} data-testid="style-favs">
          ★ Favourites
        </button>
        {(data?.groups ?? []).map((g) => (
          <button key={g.id} className={`chip${group === g.id ? ' on' : ''}`} onClick={() => setGroup(g.id)}>
            {g.label}
          </button>
        ))}
      </div>
      <CaptionTweaks p={p} patch={patch} />
      {err && <p className="err">Styles are unavailable right now: {err}</p>}
      {!data && !err && <p className="muted">Loading styles…</p>}
      <div className="style-grid" data-testid="style-grid">
        {list.map((s) => (
          <div key={s.id} style={{ position: 'relative' }}>
            <button className="style-card" aria-pressed={p.stylePreset === s.id} onClick={() => void patch({ stylePreset: s.id }).then(() => toast(`Style: ${s.name}`, 'success'))} title={s.description} data-testid="style-card">
              <img src={`/api/engine/styles/${s.id}/thumb`} alt="" loading="lazy" />
              <span className="nm">
                <span className="grow">{s.name}</span>
              </span>
            </button>
            <button
              className="fav"
              aria-pressed={favs.includes(s.id)}
              aria-label={favs.includes(s.id) ? 'Remove from favourites' : 'Add to favourites'}
              onClick={async () => {
                const next = favs.includes(s.id) ? favs.filter((x) => x !== s.id) : [...favs, s.id]
                await api('me/preferences', { method: 'PATCH', body: { favouriteStyles: next } })
                await reload()
              }}
              data-testid="style-fav"
            >
              ★
            </button>
          </div>
        ))}
      </div>
      {data && !list.length && <p className="muted">No styles match.</p>}
    </>
  )
}

/** Move captions up/down, size, text colour, highlight colour and outline: a merge patch over the chosen style. */
function CaptionTweaks({ p, patch }: { p: Project; patch: (d: Record<string, unknown>) => Promise<unknown> }) {
  const ov: Record<string, any> = p.styleOverrides ?? {}
  const [y, setY] = useState<number>(ov.position?.y ?? 0.72)
  const [size, setSize] = useState<number>(ov.font?.size ?? 0.068)
  useEffect(() => {
    setY(ov.position?.y ?? 0.72)
    setSize(ov.font?.size ?? 0.068)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [p.id, p.stylePreset])
  const save = (d: Record<string, unknown>) => {
    const next: Record<string, any> = { ...ov }
    for (const [k, v] of Object.entries(d)) next[k] = v === null ? null : typeof v === 'object' && !Array.isArray(v) ? { ...(ov[k] ?? {}), ...(v as object) } : v
    return patch({ styleOverrides: next })
  }
  const SWATCH = ['#FFFFFF', '#111111', '#FFE14D', '#FF4D6D', '#34C759', '#3BC8FF', '#9B5DE5', '#FF9F1C']
  return (
    <details className="card flat col" style={{ padding: 12, gap: 10 }} data-testid="caption-tweaks">
      <summary style={{ cursor: 'pointer', fontWeight: 600 }}>Customize: position, size, colours</summary>
      <div className="kv">
        <span>Position</span>
        <div className="seg">
          {[
            ['Top', 0.14],
            ['Middle', 0.5],
            ['Bottom', 0.8],
          ].map(([l, v]) => (
            <button key={l as string} aria-pressed={Math.abs(y - (v as number)) < 0.02} onClick={() => (setY(v as number), void save({ position: { y: v } }))} data-testid={`pos-${String(l).toLowerCase()}`}>
              {l}
            </button>
          ))}
        </div>
        <span>Move up or down</span>
        <input type="range" min={0.05} max={0.95} step={0.01} value={y} onChange={(e) => setY(Number(e.target.value))} onPointerUp={() => void save({ position: { y } })} onKeyUp={() => void save({ position: { y } })} aria-label="Caption height" data-testid="pos-slider" />
        <span>Size</span>
        <input type="range" min={0.03} max={0.14} step={0.002} value={size} onChange={(e) => setSize(Number(e.target.value))} onPointerUp={() => void save({ font: { size } })} onKeyUp={() => void save({ font: { size } })} aria-label="Caption size" data-testid="size-slider" />
        <span>Text colour</span>
        <div className="row" style={{ gap: 6, flexWrap: 'wrap' }}>
          {SWATCH.map((c) => (
            <button key={c} className="swatch" style={{ background: c, width: 22, height: 22, borderRadius: 6, border: '1px solid #555' }} aria-label={`Text ${c}`} aria-pressed={ov.fill?.color === c} onClick={() => void save({ fill: { kind: 'solid', color: c } })} data-testid="fill-swatch" />
          ))}
          <input type="color" aria-label="Custom text colour" value={ov.fill?.color ?? '#ffffff'} onChange={(e) => void save({ fill: { kind: 'solid', color: e.target.value.toUpperCase() } })} />
        </div>
        <span>Highlight colour</span>
        <div className="row" style={{ gap: 6, flexWrap: 'wrap' }}>
          {SWATCH.map((c) => (
            <button key={c} className="swatch" style={{ background: c, width: 22, height: 22, borderRadius: 6, border: '1px solid #555' }} aria-label={`Highlight ${c}`} aria-pressed={ov.active?.color === c} onClick={() => void save({ active: { color: c } })} data-testid="active-swatch" />
          ))}
        </div>
        <span>Outline</span>
        <div className="seg">
          <button aria-pressed={ov.stroke === null} onClick={() => void save({ stroke: null })}>Off</button>
          <button aria-pressed={ov.stroke?.width === 0.08} onClick={() => void save({ stroke: { color: '#000000', width: 0.08 } })}>Thin</button>
          <button aria-pressed={ov.stroke?.width === 0.16} onClick={() => void save({ stroke: { color: '#000000', width: 0.16 } })}>Thick</button>
        </div>
      </div>
      <button className="btn sm ghost" onClick={() => void patch({ styleOverrides: ov.font?.family ? { font: { family: ov.font.family } } : null })} data-testid="tweaks-reset">
        Reset to the style's look
      </button>
    </details>
  )
}

/** Brand fonts: upload a .ttf/.otf (count set by plan), pick or remove it. */
function MyFonts({ current, pick }: { current?: string | null; pick: (family: string) => void }) {
  const toast = useToast()
  const [d, setD] = useState<{ fonts: { id: string; family: string }[]; max: number } | null>(null)
  const [busy, setBusy] = useState(false)
  const load = () => api('engine/fonts/mine').then(setD).catch(() => {})
  useEffect(() => {
    void load()
  }, [])
  const upload = async (f: File) => {
    setBusy(true)
    try {
      const r = await fetch('/api/engine/fonts/upload', { method: 'POST', body: await f.arrayBuffer(), headers: { 'content-type': 'application/octet-stream' }, credentials: 'include' })
      const j = await r.json().catch(() => ({}))
      if (!r.ok) throw new Error(j.error ?? `Upload failed (${r.status})`)
      setD({ fonts: j.fonts, max: j.max })
      pick(j.font.id)
      toast(`Font added: ${j.font.family}`, 'success')
    } catch (e) {
      toast((e as Error).message, 'error')
    } finally {
      setBusy(false)
    }
  }
  if (!d) return null
  return (
    <div className="card flat col" style={{ padding: 10, gap: 6 }} data-testid="my-fonts">
      <div className="row" style={{ gap: 8 }}>
        <b className="grow" style={{ fontSize: 13 }}>Your fonts ({d.fonts.length}/{d.max})</b>
        <label className={`btn sm${d.fonts.length >= d.max ? ' ghost' : ''}`} style={{ cursor: d.max ? 'pointer' : 'not-allowed' }} title={d.max ? 'Upload a .ttf or .otf you have the right to use' : 'Custom fonts need a paid plan'}>
          {busy ? 'Uploading…' : 'Upload font'}
          <input type="file" accept=".ttf,.otf,font/ttf,font/otf" hidden disabled={busy || !d.max} onChange={(e) => e.target.files?.[0] && void upload(e.target.files[0])} data-testid="font-upload" />
        </label>
      </div>
      {d.fonts.map((f) => (
        <div key={f.id} className="row" style={{ gap: 8 }}>
          <button className="font-row grow" aria-pressed={current === f.id} onClick={() => pick(f.id)}>
            <b>{f.family}</b>
          </button>
          <button className="btn sm ghost" aria-label={`Remove ${f.family}`} onClick={() => api(`engine/fonts/mine/${f.id}`, { method: 'DELETE' }).then(setD as never).then(load)}>
            ×
          </button>
        </div>
      ))}
    </div>
  )
}

function FontPanel({ p, patch }: { p: Project; patch: (d: Record<string, unknown>) => Promise<unknown> }) {
  const toast = useToast()
  const [q, setQ] = useState('')
  const lang = langByCode(p.language)
  const [scriptOnly, setScriptOnly] = useState(Boolean(lang && lang.group === 'indic'))
  const [data, setData] = useState<{ fonts: any[]; total: number } | null>(null)
  const [err, setErr] = useState<string | null>(null)
  const script = scriptOnly && lang ? SCRIPT_OF[lang.code] ?? '' : ''
  useEffect(() => {
    const h = setTimeout(() => api(`engine/fonts?q=${encodeURIComponent(q)}&script=${encodeURIComponent(script)}`).then((d) => (setData(d), setErr(null))).catch((e) => setErr((e as Error).message)), 180)
    return () => clearTimeout(h)
  }, [q, script])
  const pick = (family: string) => {
    const ov = { ...(p.styleOverrides ?? {}), font: { ...((p.styleOverrides ?? {}).font ?? {}), family } }
    void patch({ font: family, styleOverrides: ov }).then(() => toast(`Font: ${family}`, 'success'))
  }
  return (
    <>
      <h4>Font</h4>
      <MyFonts current={p.font} pick={pick} />
      <input className="input" placeholder="Search fonts…" value={q} onChange={(e) => setQ(e.target.value)} data-testid="font-search" />
      {lang?.group === 'indic' && (
        <label className="check">
          <input type="checkbox" checked={scriptOnly} onChange={(e) => setScriptOnly(e.target.checked)} />
          <span>Only fonts that have every {lang.name} letter</span>
        </label>
      )}
      {err && <p className="err">Fonts are unavailable right now: {err}</p>}
      <div className="col" style={{ gap: 2 }} data-testid="font-list">
        {(data?.fonts ?? []).map((f) => (
          <button key={f.id} className="font-row" aria-pressed={p.font === f.family} onClick={() => pick(f.family)} data-testid="font-row">
            <span className="grow">
              <b>{f.family}</b>
              <div className="faint" style={{ fontSize: 12 }}>
                {(f.scripts ?? []).slice(0, 4).join(' · ')} {f.variable ? '· variable' : ''}
              </div>
            </span>
            <span className="badge" title={f.on_demand ? 'From the Google Fonts library: downloads the first time you use it' : undefined}>{f.on_demand ? 'library' : f.category}</span>
          </button>
        ))}
      </div>
      {data && <p className="hint">{data.total ?? data.fonts.length} fonts, the whole Google Fonts library included · all free licences (OFL / Apache / UFL). The live overlay uses your browser's font; “Exact preview” shows the real one.</p>}
    </>
  )
}
const SCRIPT_OF: Record<string, string> = { hi: 'Devanagari', mr: 'Devanagari', ne: 'Devanagari', sa: 'Devanagari', kok: 'Devanagari', mai: 'Devanagari', doi: 'Devanagari', brx: 'Devanagari', bn: 'Bengali', as: 'Bengali', ta: 'Tamil', te: 'Telugu', kn: 'Kannada', ml: 'Malayalam', gu: 'Gujarati', pa: 'Gurmukhi', or: 'Oriya', ur: 'Arabic', sd: 'Arabic', ks: 'Arabic', sat: 'Ol Chiki', mni: 'Bengali' }

// -----------------------------------------------------------------------------------------------------
function TrimPanel({ p, cuts, words, seek, setP, run, busy }: { p: Project; cuts: any[]; words: Word[]; seek: (s: number) => void; setP: React.Dispatch<React.SetStateAction<Project | null>>; run: RunFn; busy: string | null }) {
  const saved = cuts.filter((c) => c.active).reduce((a, c) => a + (c.end - c.start), 0)
  const toggleCut = (c: any) =>
    run('cut', async () => {
      const r = await api(`engine/projects/${p.id}/trim-toggle`, { body: { cutId: c.id, active: !c.active } })
      const plan = r.trimPlan?.plan ?? r.trimPlan
      setP((x) => (x ? { ...x, trimPlan: plan } : x))
    })
  return (
    <>
      <div className="row">
        <h4 className="grow">Auto Trim</h4>
        <button className="btn sm" disabled={!words.length || busy !== null} title={!words.length ? 'Generate captions first — Auto Trim reads the words' : undefined} onClick={() => run('plan', async () => { const r = await api(`engine/projects/${p.id}/trim-plan`, { method: 'POST' }); setP((x) => (x ? { ...x, trimPlan: r.trimPlan } : x)) }, 'Cuts found')} data-testid="trim-run">
          {cuts.length ? 'Find again' : 'Find cuts'}
        </button>
      </div>
      {cuts.length > 0 ? (
        <>
          <p className="muted" style={{ margin: 0 }} data-testid="trim-summary">
            {cuts.filter((c) => c.active).length} of {cuts.length} {cuts.length === 1 ? 'cut' : 'cuts'} on · saves <b>{saved.toFixed(1)} s</b>. Cuts that are on are left out of your export; your original is never changed — restore any cut.
          </p>
          <div className="row wrap">
            <button className="btn sm ghost" disabled={busy !== null} onClick={() => run('all', async () => { let plan = p.trimPlan; for (const c of cuts.filter((x) => !x.active)) { const r = await api(`engine/projects/${p.id}/trim-toggle`, { body: { cutId: c.id, active: true } }); plan = r.trimPlan?.plan ?? r.trimPlan } setP((x) => (x ? { ...x, trimPlan: plan } : x)) })} data-testid="trim-all-on">
              Apply all
            </button>
            <button className="btn sm ghost" disabled={busy !== null} onClick={() => run('none', async () => { let plan = p.trimPlan; for (const c of cuts.filter((x) => x.active)) { const r = await api(`engine/projects/${p.id}/trim-toggle`, { body: { cutId: c.id, active: false } }); plan = r.trimPlan?.plan ?? r.trimPlan } setP((x) => (x ? { ...x, trimPlan: plan } : x)) })} data-testid="trim-all-off">
              Restore all
            </button>
          </div>
          <div className="col" style={{ gap: 6 }} data-testid="cut-list">
            {cuts.map((c) => {
              const r = REASON[String(c.reason).toLowerCase()] ?? { label: c.reason, cls: '' }
              return (
                <div key={c.id} className={`cut-row${c.active ? '' : ' off'}`} data-testid="cut-row">
                  <button className="btn sm ghost" style={{ padding: '0 6px' }} onClick={() => seek(Math.max(0, c.start - 1))} data-help="Play from just before this cut">
                    <span className="tc">{fmtTime(c.start)}</span>
                  </button>
                  <div className="grow">
                    <span className={`chip ${r.cls}`} style={{ height: 22 }}>
                      {r.label}
                    </span>{' '}
                    <span style={{ fontSize: 13 }}>{c.detail}</span>
                    <div className="faint" style={{ fontSize: 12 }}>
                      {(c.end - c.start).toFixed(2)} s{c.words?.length ? ` · “${c.words.map((i: number) => words[i]?.text).filter(Boolean).join(' ')}”` : ''}
                    </div>
                  </div>
                  <button className="btn sm" disabled={busy !== null} onClick={() => void toggleCut(c)} data-testid="cut-toggle">
                    {c.active ? 'Restore' : 'Cut'}
                  </button>
                </div>
              )
            })}
          </div>
        </>
      ) : (
        <p className="muted">{words.length ? 'Find long pauses, “umm”s, stutters and repeated takes. You review every cut before export.' : 'Auto Trim reads the captions — generate them first.'}</p>
      )}
    </>
  )
}

// -----------------------------------------------------------------------------------------------------
function MusicPanel({ tl, commit, t, duration }: { tl: Timeline; commit: (x: Timeline) => void; t: number; duration: number }) {
  const toast = useToast()
  const [lib, setLib] = useState<any[] | null>(null)
  const [playingId, setPlayingId] = useState<string | null>(null)
  const [upPct, setUpPct] = useState<number | null>(null)
  const audio = useRef<HTMLAudioElement | null>(null)
  const fileRef = useRef<HTMLInputElement>(null)
  useEffect(() => {
    api('library/music').then((r) => setLib(r.tracks)).catch(() => setLib([]))
    return () => audio.current?.pause()
  }, [])
  const add = (src: string, label: string, len: number) => {
    const next = structuredClone(tl)
    const lane = next.tracks.find((x) => x.kind === 'music')!
    lane.clips = [...(lane.clips ?? []), { id: uid(), src, in: 0, out: Math.min(len, duration), start: Math.min(t, Math.max(0, duration - 1)), volume: 0.35, fade_in: 1, fade_out: 1.5, label }]
    commit(next)
    toast(`Added “${label}” to the music lane`, 'success')
  }
  const preview = (tr: any) => {
    if (playingId === tr.id) {
      audio.current?.pause()
      setPlayingId(null)
      return
    }
    audio.current?.pause()
    audio.current = new Audio(tr.previewUrl)
    void audio.current.play()
    audio.current.onended = () => setPlayingId(null)
    setPlayingId(tr.id)
  }
  return (
    <>
      <h4>Music</h4>
      <label className="check">
        <input type="checkbox" checked={tl.ducking?.enabled ?? true} onChange={(e) => commit({ ...tl, ducking: { ...(tl.ducking ?? {}), enabled: e.target.checked } })} data-testid="ducking" />
        <span>Lower the music while someone speaks</span>
      </label>
      <div className="col" style={{ gap: 6 }} data-testid="music-library">
        {(lib ?? []).map((tr) => (
          <div className="music-row" key={tr.id}>
            <button className="btn icon sm" onClick={() => preview(tr)} aria-label={`Preview ${tr.title}`} data-testid="music-preview">
              {playingId === tr.id ? <I.pause width={14} height={14} /> : <I.play width={14} height={14} />}
            </button>
            <div className="grow">
              <b>{tr.title}</b>
              <div className="faint" style={{ fontSize: 12 }}>
                {tr.mood} · {tr.bpm} bpm · {tr.duration}s · {tr.licence}
              </div>
            </div>
            <button className="btn sm" onClick={() => add(tr.enginePath, tr.title, tr.duration)} data-testid="music-add">
              Add
            </button>
          </div>
        ))}
        {lib === null && <p className="muted">Loading the library…</p>}
      </div>
      <input ref={fileRef} type="file" accept="audio/*" hidden onChange={async (e) => {
        const f = e.target.files?.[0]
        if (!f) return
        try {
          setUpPct(0)
          const r = await resumableUpload(f, { kind: 'music', onProgress: (x) => setUpPct(Math.round((x.sent / x.total) * 100)) })
          add(r.enginePath!, f.name.replace(/\.[^.]+$/, ''), Number(r.probe?.duration ?? 30))
        } catch (err) {
          toast((err as Error).message, 'error')
        } finally {
          setUpPct(null)
        }
      }} />
      <button className="btn" onClick={() => fileRef.current?.click()} disabled={upPct !== null} data-testid="music-upload">
        {upPct !== null ? `Uploading ${upPct}%` : 'Upload your own track'}
      </button>
      <p className="hint">Only use music you have the rights to. Library tracks are Vaakya Originals, free for any use (CC0).</p>
    </>
  )
}

function TextPanel({ tl, commit, t, sel, setSel }: { tl: Timeline; commit: (x: Timeline) => void; t: number; sel: { lane: number; id: string } | null; setSel: (s: { lane: number; id: string } | null) => void }) {
  const li = tl.tracks.findIndex((x) => x.kind === 'text')
  const lane = tl.tracks[li]
  const clip = sel && sel.lane === li ? lane.clips?.find((c) => c.id === sel.id) : undefined
  const upd = (patch: Partial<NonNullable<Clip['text']>>, c?: Partial<Clip>) => {
    if (!clip) return
    const next = structuredClone(tl)
    next.tracks[li].clips = (next.tracks[li].clips ?? []).map((x) => (x.id === clip.id ? { ...x, ...c, text: { ...(x.text ?? { text: '' }), ...patch } } : x))
    commit(next)
  }
  return (
    <>
      <h4>Text</h4>
      <button
        className="btn primary"
        onClick={() => {
          const next = structuredClone(tl)
          const id = uid()
          next.tracks[li].clips = [...(next.tracks[li].clips ?? []), { id, start: +t.toFixed(2), end: +(t + 3).toFixed(2), text: { text: 'Your title', size: 0.07, color: '#FFFFFF', y: 0.2, x: 0.5 } }]
          commit(next)
          setSel({ lane: li, id })
        }}
        data-testid="text-add"
      >
        <I.plus width={16} height={16} /> Add text at {fmtTime(t)}
      </button>
      {clip?.text ? (
        <div className="col" data-testid="text-inspector">
          <div className="field">
            <label className="label">Text</label>
            <textarea className="textarea" value={clip.text.text} onChange={(e) => upd({ text: e.target.value })} data-testid="text-value" />
          </div>
          <div className="kv">
            <span>Size</span>
            <input type="range" className="range" min={0.03} max={0.15} step={0.005} value={clip.text.size ?? 0.07} onChange={(e) => upd({ size: Number(e.target.value) })} />
            <span>Height</span>
            <input type="range" className="range" min={0.05} max={0.95} step={0.01} value={clip.text.y ?? 0.2} onChange={(e) => upd({ y: Number(e.target.value) })} />
            <span>Colour</span>
            <input type="color" value={clip.text.color ?? '#ffffff'} onChange={(e) => upd({ color: e.target.value })} />
            <span>Shows</span>
            <span className="tc">
              {fmtTime(clip.start ?? 0)} → {fmtTime(clip.end ?? 0)}
            </span>
          </div>
        </div>
      ) : (
        <p className="muted">Select a text clip on the timeline to edit it.</p>
      )}
    </>
  )
}

function AiPanel({ p, patch, run, busy, reload }: { p: Project; patch: (d: Record<string, unknown>) => Promise<unknown>; run: RunFn; busy: string | null; reload: () => Promise<unknown> }) {
  const [lang, setLang] = useState<string>(p.language || '')
  return (
    <>
      <h4>Language &amp; AI</h4>
      <div className="field">
        <span className="label">Spoken language of this video</span>
        <LanguagePicker value={lang} onChange={(c) => (setLang(c), void patch({ language: c || null }))} testid="ed-lang" />
      </div>
      <LanguageAI languages={[lang || '*']} compact />
      <button
        className="btn"
        disabled={busy !== null || !(p.upload || p.audioUpload || p.media)}
        title={!(p.upload || p.audioUpload || p.media) ? 'Upload a video first' : undefined}
        onClick={() =>
          run('recap', async () => {
            if ((p.words ?? []).length && !confirm('Caption again with these settings? Your word edits will be replaced. This uses minutes unless your own provider runs it.')) return
            await api(`engine/projects/${p.id}/transcribe`, { method: 'POST' })
            await reload()
          }, 'Captioning started')
        }
        data-testid="recaption"
      >
        Caption again with these settings
      </button>
      <a className="btn ghost sm" href="/settings">
        All languages &amp; keys →
      </a>
    </>
  )
}

function CanvasPanel({ tl, commit, patch }: { tl: Timeline; commit: (x: Timeline) => void; patch: (d: Record<string, unknown>) => Promise<unknown> }) {
  return (
    <>
      <h4>Canvas</h4>
      <div className="grid c2">
        {['9:16', '1:1', '4:5', '16:9', 'original'].map((a) => (
          <button key={a} className="tile" aria-pressed={tl.aspect === a} onClick={() => (commit({ ...tl, aspect: a }), void patch({ aspect: a }))} data-testid={`aspect-${a}`}>
            <b>{a === 'original' ? 'Original' : a}</b>
            <div className="faint" style={{ fontSize: 12 }}>
              {a === '9:16' ? 'Reels, Shorts' : a === '1:1' ? 'Square' : a === '4:5' ? 'Feed' : a === '16:9' ? 'YouTube' : 'Keep the source'}
            </div>
          </button>
        ))}
      </div>
      <label className="row">
        <span className="grow">Background</span>
        <input type="color" value={tl.background.slice(0, 7)} onChange={(e) => (commit({ ...tl, background: e.target.value }), void patch({ background: e.target.value }))} data-testid="bg-color" />
      </label>
    </>
  )
}

// =====================================================================================================
function TimelineView(props: {
  tl: Timeline
  commit: (x: Timeline) => void
  t: number
  seek: (s: number) => void
  zoom: number
  duration: number
  mediaDur: number
  lines: { start: number; end: number; idx: number[] }[]
  words: Word[]
  cuts: any[]
  sel: { lane: number; id: string } | null
  setSel: (s: { lane: number; id: string } | null) => void
}) {
  const { tl, commit, t, seek, zoom, duration, mediaDur, lines, words, cuts, sel, setSel } = props
  const toast = useToast()
  const srcDur = (c: Clip) => (c.src && /library\/music/.test(c.src) ? c.out ?? 30 : c.out ?? mediaDur)
  const total = Math.max(duration, ...tl.tracks.flatMap((tr) => layout(tr, srcDur).map((l) => l.start + l.len))) + 2
  const W = total * zoom
  const drag = useRef<{ lane: number; id: string; side: 'l' | 'r' | 'm'; x0: number; clip: Clip } | null>(null)
  const ref = useRef<HTMLDivElement>(null)

  const selLane = sel ? tl.tracks[sel.lane] : null
  const selClip = sel && selLane ? selLane.clips?.find((c) => c.id === sel.id) : undefined
  const update = (c: Partial<Clip>) => {
    if (!sel || !selClip) return
    const next = structuredClone(tl)
    next.tracks[sel.lane].clips = (next.tracks[sel.lane].clips ?? []).map((x) => (x.id === sel.id ? { ...x, ...c } : x))
    commit(next)
  }
  const split = () => {
    if (!sel || !selLane) return toast('Select a clip first', 'info')
    const clips = splitAt(selLane, t, srcDur)
    if (!clips) return toast('Move the playhead inside the selected clip to split it', 'info')
    const next = structuredClone(tl)
    next.tracks[sel.lane].clips = clips
    commit(next)
  }
  const del = () => {
    if (!sel || !selLane) return
    const next = structuredClone(tl)
    next.tracks[sel.lane].clips = (next.tracks[sel.lane].clips ?? []).filter((x) => x.id !== sel.id)
    commit(next)
    setSel(null)
  }

  useEffect(() => {
    const move = (e: PointerEvent) => {
      const d = drag.current
      if (!d) return
      const dt = (e.clientX - d.x0) / zoom
      const next = structuredClone(tl)
      const lane = next.tracks[d.lane]
      lane.clips = (lane.clips ?? []).map((c) => {
        if (c.id !== d.id) return c
        const o = d.clip
        if (o.text) {
          if (d.side === 'l') return { ...c, start: Math.max(0, +((o.start ?? 0) + dt).toFixed(2)) }
          if (d.side === 'r') return { ...c, end: Math.max((o.start ?? 0) + 0.2, +((o.end ?? 0) + dt).toFixed(2)) }
          const len = (o.end ?? 0) - (o.start ?? 0)
          const s = Math.max(0, +((o.start ?? 0) + dt).toFixed(2))
          return { ...c, start: s, end: s + len }
        }
        const sp = o.speed || 1
        if (d.side === 'l') return { ...c, in: Math.max(0, Math.min((o.out ?? srcDur(o)) - 0.1, +((o.in ?? 0) + dt * sp).toFixed(2))), ...(lane.kind !== 'video' ? { start: Math.max(0, +((o.start ?? 0) + dt).toFixed(2)) } : {}) }
        if (d.side === 'r') return { ...c, out: Math.min(srcDur({ ...o, out: null }), Math.max((o.in ?? 0) + 0.1, +((o.out ?? srcDur(o)) + dt * sp).toFixed(2))) }
        if (lane.kind !== 'video') return { ...c, start: Math.max(0, +((o.start ?? 0) + dt).toFixed(2)) }
        return c
      })
      drag.current = { ...d, x0: d.x0 }
      setLive(next)
    }
    const up = () => {
      if (drag.current && liveRef.current) commit(liveRef.current)
      drag.current = null
      setLive(null)
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', up)
    return () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', up)
    }
  })
  const [live, setLiveState] = useState<Timeline | null>(null)
  const liveRef = useRef<Timeline | null>(null)
  const setLive = (x: Timeline | null) => {
    liveRef.current = x
    setLiveState(x)
  }
  const view = live ?? tl
  const step = zoom < 40 ? 10 : zoom < 90 ? 5 : 1
  const ticks = Array.from({ length: Math.floor(total / step) + 1 }, (_, i) => i * step)
  const LANE: Record<string, string> = { video: 'Video', audio: 'Audio', music: 'Music', text: 'Text', caption: 'Captions' }
  const canSplit = selLane && selLane.kind !== 'caption'

  return (
    <>
      <div className="tl-tools" data-tour="timeline-tools">
        <button className="btn sm" onClick={split} disabled={!canSplit} title={canSplit ? undefined : 'Select a clip first'} data-testid="tl-split" data-help="Split the selected clip at the playhead">
          <I.split width={14} height={14} /> Split
        </button>
        <button className="btn sm" onClick={del} disabled={!selClip} data-testid="tl-delete" data-help="Delete the selected clip">
          <I.trash width={14} height={14} /> Delete
        </button>
        <span className="sep" />
        {selClip && !selClip.text ? (
          <>
            <label className="row" style={{ gap: 6, fontSize: 12 }}>
              Speed
              <select className="select" style={{ height: 30, width: 78 }} value={selClip.speed ?? 1} onChange={(e) => update({ speed: Number(e.target.value) })} data-testid="tl-speed">
                {[0.5, 0.75, 1, 1.25, 1.5, 2].map((s) => (
                  <option key={s} value={s}>
                    {s}×
                  </option>
                ))}
              </select>
            </label>
            <label className="row" style={{ gap: 6, fontSize: 12 }}>
              Volume
              <input type="range" className="range" min={0} max={2} step={0.05} value={selClip.volume ?? 1} onChange={(e) => update({ volume: Number(e.target.value) })} style={{ width: 90 }} data-testid="tl-volume" />
              <span className="tc">{Math.round((selClip.volume ?? 1) * 100)}%</span>
            </label>
            <label className="row" style={{ gap: 6, fontSize: 12 }}>
              Fade in
              <input type="number" className="input" style={{ height: 30, width: 62 }} min={0} max={10} step={0.25} value={selClip.fade_in ?? 0} onChange={(e) => update({ fade_in: Number(e.target.value) })} data-testid="tl-fadein" />
            </label>
            <label className="row" style={{ gap: 6, fontSize: 12 }}>
              Fade out
              <input type="number" className="input" style={{ height: 30, width: 62 }} min={0} max={10} step={0.25} value={selClip.fade_out ?? 0} onChange={(e) => update({ fade_out: Number(e.target.value) })} data-testid="tl-fadeout" />
            </label>
            <span className="faint" style={{ fontSize: 12 }}>
              Trim: drag the clip edges
            </span>
          </>
        ) : (
          <span className="faint" style={{ fontSize: 12 }}>
            {selClip ? 'Drag a text clip to move it, its edges to change when it shows.' : 'Select a clip to split, trim, change speed, volume or fades.'}
          </span>
        )}
      </div>
      <div className="timeline" ref={ref} data-testid="timeline" data-tour="timeline">
        <div className="tl-inner" style={{ width: W + 96 }}>
          <div className="ruler" style={{ width: W }} onPointerDown={(e) => seek((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left) / zoom)}>
            {ticks.map((s) => (
              <span key={s} style={{ left: s * zoom }}>
                {fmtTime(s).replace(/\.0$/, '')}
              </span>
            ))}
          </div>
          {view.tracks.map((tr: Track, li: number) => (
            <div className="lane" key={tr.kind + li} data-testid={`lane-${tr.kind}`}>
              <div className="lname">{LANE[tr.kind]}</div>
              <div className="ltrack" style={{ width: W }} onPointerDown={(e) => e.target === e.currentTarget && (seek((e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left) / zoom), setSel(null))}>
                {tr.kind === 'caption'
                  ? lines.map((l, k) => (
                      <div key={k} className="clip cap" style={{ left: l.start * zoom, width: Math.max(4, (l.end - l.start) * zoom) }} onClick={() => seek(l.start)} title={l.idx.map((i) => words[i]?.text).join(' ')}>
                        {l.idx.map((i) => words[i]?.text).join(' ')}
                      </div>
                    ))
                  : layout(tr, srcDur).map(({ clip, start, len }) => (
                      <div
                        key={clip.id}
                        className={`clip ${tr.kind}${sel?.lane === li && sel.id === clip.id ? ' sel' : ''}`}
                        style={{ left: start * zoom, width: Math.max(8, len * zoom) }}
                        onPointerDown={(e) => {
                          setSel({ lane: li, id: clip.id })
                          if ((e.target as HTMLElement).classList.contains('h')) return
                          drag.current = { lane: li, id: clip.id, side: 'm', x0: e.clientX, clip }
                        }}
                        data-testid="clip"
                      >
                        <span className="h l" onPointerDown={(e) => (setSel({ lane: li, id: clip.id }), (drag.current = { lane: li, id: clip.id, side: 'l', x0: e.clientX, clip }))} />
                        {clip.text?.text ?? clip.label ?? (tr.kind === 'video' ? 'Video' : clip.src?.split('/').pop())}
                        {clip.speed && clip.speed !== 1 ? ` · ${clip.speed}×` : ''}
                        <span className="h r" onPointerDown={(e) => (setSel({ lane: li, id: clip.id }), (drag.current = { lane: li, id: clip.id, side: 'r', x0: e.clientX, clip }))} />
                      </div>
                    ))}
                {tr.kind === 'video' &&
                  cuts
                    .filter((c) => c.active)
                    .map((c) => <div key={`cut${c.id}`} className="clip cut" style={{ left: c.start * zoom, width: Math.max(3, (c.end - c.start) * zoom), pointerEvents: 'none' }} title="Auto Trim cut" />)}
                {tr.kind === 'video' && !(tr.clips ?? []).length && <span className="faint" style={{ fontSize: 12, padding: 10, position: 'absolute' }}>Video appears here when the upload finishes.</span>}
              </div>
            </div>
          ))}
          <div className="playhead" style={{ left: 96 + t * zoom }} />
        </div>
      </div>
    </>
  )
}

// =====================================================================================================
const VIDEO_FORMATS = [
  { key: 'mp4_h264', label: 'MP4 · H.264', container: 'mp4', codec: 'h264', hint: 'Plays everywhere' },
  { key: 'mp4_hevc', label: 'MP4 · H.265', container: 'mp4', codec: 'h265', hint: 'Smaller files' },
  { key: 'mov_h264', label: 'MOV · H.264', container: 'mov', codec: 'h264', hint: 'For editors' },
  { key: 'webm_vp9', label: 'WebM · VP9', container: 'webm', codec: 'vp9', hint: 'For the web' },
  { key: 'm4a_aac', label: 'Audio · M4A', container: 'm4a', codec: 'aac', hint: 'Sound only' },
  { key: 'mp3', label: 'Audio · MP3', container: 'mp3', codec: 'mp3', hint: 'Sound only' },
  { key: 'wav', label: 'Audio · WAV', container: 'wav', codec: 'pcm', hint: 'Sound only, lossless' },
]
const SUB_FORMATS = [
  { key: 'srt', label: 'SRT' },
  { key: 'vtt', label: 'WebVTT' },
  { key: 'ass', label: 'ASS (styled)' },
  { key: 'txt', label: 'Plain text' },
  { key: 'json', plan: 'json_words', label: 'JSON words' },
]

function ExportDialog({ p, words, onClose }: { p: Project; words: Word[]; onClose: () => void }) {
  const toast = useToast()
  const [tab, setTab] = useState<'video' | 'subs'>('video')
  const [sum, setSum] = useState<any>(null)
  const [fmt, setFmt] = useState('mp4_h264')
  const [res, setRes] = useState(1080)
  const [fps, setFps] = useState(30)
  const [quality, setQuality] = useState('standard')
  const [behind, setBehind] = useState(false)
  const [subFmt, setSubFmt] = useState('srt')
  const [script, setScript] = useState<'native' | 'roman'>('native')
  const [job, setJob] = useState<{ id: string; status: string; error?: string | null; report?: any } | null>(null)
  const { busy, run } = useAction()
  useEffect(() => {
    api('me/summary').then(setSum).catch((e) => toast((e as Error).message, 'error'))
  }, [toast])
  useEffect(() => {
    if (!job || job.status === 'done' || job.status === 'failed') return
    const h = setInterval(() => api(`engine/projects/${p.id}/renders/${job.id}`).then(setJob).catch(() => {}), 2000)
    return () => clearInterval(h)
  }, [job, p.id])
  const limits = sum?.limits
  const allowed = (k: string) => !limits?.exportFormats || limits.exportFormats.includes(k)
  const qOk = (q: string) => !limits?.bitratePresets || limits.bitratePresets.includes(q)
  const cloudLeft = sum?.cloudExport?.seconds ?? 0
  const f = VIDEO_FORMATS.find((x) => x.key === fmt)!
  const audioOnly = ['m4a', 'mp3', 'wav'].includes(f.container)
  const lang = langByCode(p.language)
  const hasMedia = Boolean(p.upload || p.media)

  return (
    <Modal title="Export" onClose={onClose} wide>
      <div className="seg" role="tablist" style={{ marginBottom: 14 }}>
        <button aria-pressed={tab === 'video'} onClick={() => setTab('video')} data-testid="tab-video">
          Video
        </button>
        <button aria-pressed={tab === 'subs'} onClick={() => setTab('subs')} data-testid="tab-subs">
          Subtitles
        </button>
      </div>
      {!sum ? (
        <p className="muted">Checking your plan…</p>
      ) : tab === 'video' ? (
        <div className="col" style={{ gap: 14 }}>
          <div className="grid c3" data-testid="formats">
            {VIDEO_FORMATS.map((x) => (
              <button key={x.key} className="tile" aria-pressed={fmt === x.key} disabled={!allowed(x.key)} title={allowed(x.key) ? x.hint : `Not in your ${sum.plan} plan — upgrade to unlock`} onClick={() => setFmt(x.key)} style={!allowed(x.key) ? { opacity: 0.45, cursor: 'not-allowed' } : undefined} data-testid={`fmt-${x.key}`}>
                <b>{x.label}</b>
                <div className="faint" style={{ fontSize: 12 }}>
                  {allowed(x.key) ? x.hint : 'Upgrade to unlock'}
                </div>
              </button>
            ))}
          </div>
          {!audioOnly && (
            <div className="kv">
              <span>Resolution</span>
              <div className="seg">
                {[720, 1080, 1440, 2160].map((r) => (
                  <button key={r} aria-pressed={res === r} disabled={r > 1080} title={r > 1080 ? (limits.maxHeight >= r ? '4K renders on your own device with the Vaakya desktop app (cloud export is up to 1080p)' : `Your plan exports up to ${limits.maxHeight}p`) : undefined} onClick={() => setRes(r)} data-testid={`res-${r}`}>
                    {r === 2160 ? '4K' : `${r}p`}
                  </button>
                ))}
              </div>
              <span>Frame rate</span>
              <div className="seg">
                {[24, 25, 30, 60].map((x) => (
                  <button key={x} aria-pressed={fps === x} disabled={x > 30} title={x > 30 ? '60 fps renders on your own device with the desktop app' : undefined} onClick={() => setFps(x)}>
                    {x} fps
                  </button>
                ))}
              </div>
            </div>
          )}
          <div className="kv">
            <span>Quality</span>
            <div className="seg">
              {['draft', 'standard', 'high', 'max'].map((q) => (
                <button key={q} aria-pressed={quality === q} disabled={!qOk(q)} title={!qOk(q) ? 'Upgrade for this quality' : undefined} onClick={() => setQuality(q)} data-testid={`q-${q}`}>
                  {q[0].toUpperCase() + q.slice(1)}
                </button>
              ))}
            </div>
          </div>
          {!audioOnly && (
            <label className="card flat row" style={{ padding: 12, gap: 10, cursor: f.container === 'mp4' && f.codec === 'h264' ? 'pointer' : 'not-allowed', opacity: f.container === 'mp4' && f.codec === 'h264' ? 1 : 0.5 }} data-testid="behind-subject">
              <input type="checkbox" checked={behind && f.container === 'mp4' && f.codec === 'h264'} disabled={!(f.container === 'mp4' && f.codec === 'h264')} onChange={(e) => setBehind(e.target.checked)} />
              <span className="grow" style={{ fontSize: 13 }}>
                <b>Captions behind me</b> — words pass behind the person on screen.
                <span className="faint"> MP4 (H.264) only; exports take longer.</span>
              </span>
            </label>
          )}
          <div className="card flat row wrap" style={{ padding: 12 }}>
            <span className="grow" style={{ fontSize: 13 }}>
              Cloud export minutes left: <b>{Math.floor(cloudLeft / 60)}</b>
              {cloudLeft <= 0 && ' — your plan renders on your own device with the Vaakya desktop app, or upgrade for cloud export.'}
            </span>
            <a className="btn sm ghost" href="/plans">
              Plans
            </a>
          </div>
          {job && (
            <div className="card flat col" data-testid="render-status">
              <b>{job.status === 'done' ? 'Your export is ready' : job.status === 'failed' ? 'Export failed' : 'Rendering…'}</b>
              {job.error && <span className="err">{job.error}</span>}
              {job.report?.clamped?.length > 0 && <span className="hint">Adjusted: {job.report.clamped.join(', ')}</span>}
              {job.status === 'done' && (
                <a className="btn primary" href={`/api/engine/projects/${p.id}/renders/${job.id}/file`} download data-testid="render-download">
                  Download
                </a>
              )}
            </div>
          )}
          <div className="row">
            <div className="spacer" />
            <button
              className="btn primary"
              disabled={busy !== null || cloudLeft <= 0 || !allowed(fmt) || (!hasMedia && !words.length) || Boolean(job && job.status !== 'done' && job.status !== 'failed')}
              title={cloudLeft <= 0 ? 'No cloud export minutes on your plan' : !hasMedia && !words.length ? 'Add a video or captions first' : undefined}
              onClick={() =>
                run('render', async () => {
                  const r = await api(`engine/projects/${p.id}/render`, { body: { export: { container: f.container, codec: f.codec, resolution: res, fps, quality }, behindSubject: behind && !audioOnly && f.container === 'mp4' && f.codec === 'h264', idempotencyKey: crypto.randomUUID() } })
                  setJob(r)
                })
              }
              data-testid="render"
            >
              Render in the cloud
            </button>
          </div>
        </div>
      ) : (
        <div className="col" style={{ gap: 14 }}>
          <div className="grid c3">
            {SUB_FORMATS.map((x) => (
              <button key={x.key} className="tile" aria-pressed={subFmt === x.key} disabled={!allowed(x.plan ?? x.key)} title={!allowed(x.plan ?? x.key) ? 'Upgrade to unlock' : undefined} onClick={() => setSubFmt(x.key)} style={!allowed(x.plan ?? x.key) ? { opacity: 0.45, cursor: 'not-allowed' } : undefined} data-testid={`sub-${x.key}`}>
                <b>{x.label}</b>
                <div className="faint" style={{ fontSize: 12 }}>
                  {allowed(x.plan ?? x.key) ? `.${x.key}` : 'Upgrade to unlock'}
                </div>
              </button>
            ))}
          </div>
          <div className="kv">
            <span>Script</span>
            <div className="seg">
              <button aria-pressed={script === 'native'} onClick={() => setScript('native')}>
                {lang?.native ?? 'Native'}
              </button>
              <button aria-pressed={script === 'roman'} disabled={Boolean(p.language) && !lang?.roman} onClick={() => setScript('roman')} title={p.language && !lang?.roman ? 'Roman script isn’t offered for this language yet' : undefined}>
                Roman
              </button>
            </div>
          </div>
          <div className="row">
            <span className="hint grow">Subtitle files don't use any minutes.</span>
            <button className="btn primary" disabled={busy !== null || !words.length} title={!words.length ? 'Generate captions first' : undefined} onClick={() => run('subs', () => download(`engine/projects/${p.id}/export-captions`, { format: subFmt, script }, `captions.${subFmt}`), 'Downloaded')} data-testid="download-subs">
              Download {subFmt.toUpperCase()}
            </button>
          </div>
        </div>
      )}
    </Modal>
  )
}

// =====================================================================================================
const STEPS = [
  { sel: '[data-tour="stage"]', title: 'Preview', body: 'Your video with live captions. Space plays and pauses. “Exact preview” renders a frame exactly as it will export.' },
  { sel: '[data-tour="panel"]', title: 'Fix any word', body: 'Click a word to jump there, double-click to change the spelling, nudge its timing in 50 ms steps.' },
  { sel: '[data-tour="rail"]', title: 'Tools', body: 'Styles, fonts, Auto Trim, music, text and Language & AI live here. Ctrl K searches all of them.' },
  { sel: '[data-tour="timeline"]', title: 'Timeline', body: 'Video, audio, music, text and caption lanes. Select a clip to split, trim, change speed, volume or fades.' },
  { sel: '[data-tour="export"]', title: 'Export', body: 'MP4, MOV, WebM or subtitle files — only what your plan includes is switched on.' },
]

function WithTour() {
  const { me } = useMe()
  return (
    <TourHost steps={STEPS} autoStart={!me?.user?.tourDone}>
      <Editor />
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
