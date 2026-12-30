'use client'
import React, { useEffect, useState } from 'react'
import { api } from '../_ui/api'
import { RequireAuth, Shell, TourHost, useMe } from '../_ui/kit'

function Styles() {
  const { me, reload } = useMe()
  const [q, setQ] = useState('')
  const [data, setData] = useState<{ styles: any[]; groups: any[] } | null>(null)
  const [err, setErr] = useState<string | null>(null)
  const favs: string[] = me?.user?.preferences?.favouriteStyles ?? []
  useEffect(() => {
    const init = new URLSearchParams(window.location.search).get('q')
    if (init) setQ(init)
  }, [])
  useEffect(() => {
    const h = setTimeout(() => api(`engine/styles?q=${encodeURIComponent(q)}`).then((d) => (setData(d), setErr(null))).catch((e) => setErr((e as Error).message)), 180)
    return () => clearTimeout(h)
  }, [q])
  return (
    <Shell title="Styles">
      <div className="page">
        <h1>Caption styles</h1>
        <input className="input" style={{ maxWidth: 480 }} placeholder="Search styles…" value={q} onChange={(e) => setQ(e.target.value)} data-testid="styles-search" data-tour="styles-search" />
        {err && <p className="err">Styles are unavailable right now: {err}</p>}
        <div className="grid c4" style={{ marginTop: 18 }} data-testid="styles-grid">
          {(data?.styles ?? []).map((s) => (
            <div key={s.id} style={{ position: 'relative' }}>
              <div className="style-card" title={s.description}>
                <img src={`/api/engine/styles/${s.id}/thumb`} alt="" loading="lazy" />
                <span className="nm"><span className="grow">{s.name}</span><span className="faint">{s.group_label}</span></span>
              </div>
              <button className="fav" aria-pressed={favs.includes(s.id)} aria-label="Favourite" onClick={async () => { await api('me/preferences', { method: 'PATCH', body: { favouriteStyles: favs.includes(s.id) ? favs.filter((x) => x !== s.id) : [...favs, s.id] } }); await reload() }} data-testid="styles-fav">★</button>
            </div>
          ))}
        </div>
        <p className="hint">Favourites show first in the editor's style gallery.</p>
      </div>
    </Shell>
  )
}

export default function Page() {
  return (
    <RequireAuth>
      <TourHost steps={[{ sel: '[data-tour="styles-search"]', title: 'Find a look', body: 'Search by mood or name; star the ones you like.' }]}>
        <Styles />
      </TourHost>
    </RequireAuth>
  )
}
