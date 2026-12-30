'use client'
import Link from 'next/link'
import { usePathname } from 'next/navigation'
import { useEffect, useId, useRef, useState } from 'react'
import { Icon } from './Icon'

type L = { label?: string; href?: string; trackAs?: string }

export function MobileNav({ nav, signIn, cta }: { nav: L[]; signIn?: L; cta?: L }) {
  const [open, setOpen] = useState(false)
  const id = useId()
  const btn = useRef<HTMLButtonElement>(null)
  const pathname = usePathname()
  useEffect(() => setOpen(false), [pathname])
  useEffect(() => {
    if (!open) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setOpen(false)
        btn.current?.focus()
      }
    }
    document.addEventListener('keydown', onKey)
    document.documentElement.classList.add('nav-open')
    return () => {
      document.removeEventListener('keydown', onKey)
      document.documentElement.classList.remove('nav-open')
    }
  }, [open])
  const items = [...nav, ...(signIn?.href ? [signIn] : [])]
  return (
    <div className="mnav">
      <button ref={btn} type="button" className="mnav__toggle" aria-expanded={open} aria-controls={id} onClick={() => setOpen((o) => !o)}>
        <Icon name={open ? 'close' : 'menu'} />
        <span className="sr-only">{open ? 'Close menu' : 'Open menu'}</span>
      </button>
      <div id={id} className="mnav__panel" hidden={!open}>
        <ul>
          {items.map((n, i) =>
            n.href && n.label ? (
              <li key={i}>
                <Link href={n.href} data-track={n.trackAs} prefetch={false} onClick={() => setOpen(false)}>
                  {n.label}
                </Link>
              </li>
            ) : null,
          )}
        </ul>
        {cta?.href && cta.label ? (
          <Link className="btn btn--primary" href={cta.href} data-track={cta.trackAs} data-funnel="signup" prefetch={false} onClick={() => setOpen(false)}>
            {cta.label}
          </Link>
        ) : null}
      </div>
    </div>
  )
}
