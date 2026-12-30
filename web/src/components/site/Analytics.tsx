'use client'
import { usePathname } from 'next/navigation'
import { useEffect } from 'react'

/**
 * Cookie-less first-party analytics. Sends nothing when Global Privacy Control or Do-Not-Track is on.
 * Session id = random string in sessionStorage (per tab, never sent anywhere else).
 */
const ENDPOINT = '/api/site-events/track'

function sid(): string {
  try {
    let v = sessionStorage.getItem('vk-sid')
    if (!v) {
      v = Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(36).padStart(2, '0')).join('').slice(0, 20)
      sessionStorage.setItem('vk-sid', v)
    }
    return v
  } catch {
    return 'nostorage00'
  }
}

function optedOut(): boolean {
  const n = navigator as Navigator & { globalPrivacyControl?: boolean }
  return n.globalPrivacyControl === true || n.doNotTrack === '1'
}

export function send(type: string, extra: Record<string, unknown> = {}) {
  if (typeof window === 'undefined' || optedOut()) return
  const q = new URLSearchParams(location.search)
  const body = JSON.stringify({
    type,
    path: location.pathname,
    sid: sid(),
    ref: document.referrer && !document.referrer.startsWith(location.origin) ? document.referrer : undefined,
    utm: { source: q.get('utm_source') || undefined, medium: q.get('utm_medium') || undefined, campaign: q.get('utm_campaign') || undefined },
    locale: document.documentElement.lang,
    ...extra,
  })
  try {
    if (navigator.sendBeacon && navigator.sendBeacon(ENDPOINT, new Blob([body], { type: 'application/json' }))) return
  } catch {
    /* fall through */
  }
  fetch(ENDPOINT, { method: 'POST', body, headers: { 'content-type': 'application/json' }, keepalive: true }).catch(() => {})
}

export function Analytics({ enabled }: { enabled: boolean }) {
  const pathname = usePathname()
  useEffect(() => {
    if (enabled) send('pageview')
  }, [pathname, enabled])
  useEffect(() => {
    if (!enabled) return
    const onClick = (e: MouseEvent) => {
      const el = (e.target as Element | null)?.closest?.('a,button') as HTMLElement | null
      if (!el) return
      const label = el.dataset.track
      if (label) send('cta_click', { label })
      if (el.dataset.funnel === 'signup') send('signup_start', { label: label || 'signup_link' })
      const href = el.getAttribute('href')
      if (href && /^https?:\/\//.test(href) && !href.startsWith(location.origin)) send('outbound', { label: new URL(href).hostname })
    }
    document.addEventListener('click', onClick, { capture: true })
    return () => document.removeEventListener('click', onClick, { capture: true })
  }, [enabled])
  return null
}
