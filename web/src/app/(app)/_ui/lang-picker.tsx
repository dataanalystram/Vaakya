'use client'
import React, { useMemo, useState } from 'react'
import { LANGUAGES, langByCode } from '@/lib/languages'

export function LanguagePicker({ value, onChange, testid = 'lang-picker' }: { value: string; onChange: (c: string) => void; testid?: string }) {
  const [open, setOpen] = useState(false)
  const [q, setQ] = useState('')
  const cur = langByCode(value)
  const list = useMemo(() => {
    const s = q.trim().toLowerCase()
    return LANGUAGES.filter((l) => !s || l.name.toLowerCase().includes(s) || l.native.toLowerCase().includes(s) || l.code === s)
  }, [q])
  const pick = (c: string) => {
    onChange(c)
    setOpen(false)
    setQ('')
  }
  return (
    <div className="lp">
      <button type="button" className="select lp-btn" onClick={() => setOpen((o) => !o)} aria-expanded={open} data-testid={testid} data-help="The language spoken in the video. Auto-detect works, picking it is more accurate.">
        <span className="grow" style={{ textAlign: 'left' }}>
          {cur ? (
            <>
              {cur.name} <span className="faint">· {cur.native}</span>
            </>
          ) : (
            'Auto-detect'
          )}
        </span>
        <span className="faint">▾</span>
      </button>
      {open && (
        <div className="lp-pop" role="listbox">
          <input autoFocus className="input" placeholder="Search languages…" value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && setOpen(false)} data-testid={`${testid}-search`} />
          <div className="lp-list">
            {!q && (
              <button type="button" className="lp-item" onClick={() => pick('')} aria-selected={!value}>
                Auto-detect <span className="faint">· we'll figure it out</span>
              </button>
            )}
            {(['indic', 'world'] as const).map((g) => {
              const items = list.filter((l) => l.group === g)
              if (!items.length) return null
              return (
                <React.Fragment key={g}>
                  <div className="lp-group">{g === 'indic' ? 'Indian languages' : 'World languages'}</div>
                  {items.map((l) => (
                    <button type="button" key={l.code} className="lp-item" onClick={() => pick(l.code)} aria-selected={l.code === value} data-testid={`${testid}-${l.code}`}>
                      {l.name} <span className="faint">· {l.native}</span>
                    </button>
                  ))}
                </React.Fragment>
              )
            })}
            {!list.length && <div className="lp-group">No match</div>}
          </div>
        </div>
      )}
    </div>
  )
}

