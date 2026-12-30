import type { CollectionConfig, PayloadRequest } from 'payload'
import { adminOnly } from './access'

/**
 * First-party, cookie-less analytics for the marketing site. No IP address, no user id, no fingerprint is stored:
 * the session id is a random value kept in sessionStorage (dies with the tab). Respects GPC / Do-Not-Track
 * (the client never sends). Written only through POST /api/site-events/track.
 */
export const SITE_EVENT_TYPES = ['pageview', 'cta_click', 'signup_start', 'signup_complete', 'outbound'] as const

const buckets = new Map<string, { n: number; t: number }>()
function limited(key: string, max = 60): boolean {
  const now = Date.now()
  const b = buckets.get(key)
  if (!b || now - b.t > 60_000) {
    buckets.set(key, { n: 1, t: now })
    if (buckets.size > 5000) buckets.clear()
    return false
  }
  b.n++
  return b.n > max
}

const clip = (v: unknown, n: number) => (typeof v === 'string' ? v.slice(0, n) : undefined)
const cleanPath = (v: unknown) => {
  const s = clip(v, 300)
  if (!s || !s.startsWith('/')) return undefined
  return s.split('?')[0].split('#')[0]
}

export async function trackHandler(req: PayloadRequest): Promise<Response> {
  let body: Record<string, unknown> = {}
  try {
    const raw = req.text ? await req.text() : ''
    body = raw ? JSON.parse(raw) : {}
  } catch {
    return Response.json({ ok: false, error: 'bad json' }, { status: 400 })
  }
  const type = String(body.type || '')
  if (!(SITE_EVENT_TYPES as readonly string[]).includes(type)) return Response.json({ ok: false, error: 'bad type' }, { status: 400 })
  const path = cleanPath(body.path)
  if (!path) return Response.json({ ok: false, error: 'bad path' }, { status: 400 })
  const sid = clip(body.sid, 40)
  if (!sid || !/^[a-z0-9]{8,40}$/i.test(sid)) return Response.json({ ok: false, error: 'bad sid' }, { status: 400 })
  if (limited(sid)) return Response.json({ ok: false, error: 'rate' }, { status: 429 })

  const h = req.headers
  const ua = h.get('user-agent') || ''
  if (/bot|crawl|spider|lighthouse|headless/i.test(ua) && !body.test) return new Response(null, { status: 204 })
  let referrerHost: string | undefined
  try {
    const r = clip(body.ref, 500)
    if (r) referrerHost = new URL(r).hostname.replace(/^www\./, '').slice(0, 100)
  } catch {
    /* ignore */
  }
  const utm = (body.utm && typeof body.utm === 'object' ? body.utm : {}) as Record<string, unknown>
  await req.payload.create({
    collection: 'site-events',
    overrideAccess: true,
    data: {
      type,
      path,
      label: clip(body.label, 80),
      sid,
      referrerHost,
      utmSource: clip(utm.source, 60),
      utmMedium: clip(utm.medium, 60),
      utmCampaign: clip(utm.campaign, 80),
      device: /Mobi|Android|iPhone/i.test(ua) ? 'mobile' : /iPad|Tablet/i.test(ua) ? 'tablet' : 'desktop',
      country: clip(h.get('cf-ipcountry') || undefined, 2),
      locale: clip(body.locale, 5),
    } as never,
  })
  return new Response(null, { status: 204 })
}

export const SiteEvents: CollectionConfig = {
  slug: 'site-events',
  labels: { singular: 'Site event', plural: 'Site analytics events' },
  admin: { group: 'Website', defaultColumns: ['type', 'path', 'label', 'createdAt'], description: 'Cookie-less first-party analytics. See the Site analytics dashboard.' },
  access: { read: adminOnly, create: () => false, update: () => false, delete: adminOnly },
  endpoints: [{ path: '/track', method: 'post', handler: trackHandler }],
  timestamps: true,
  fields: [
    { name: 'type', type: 'select', required: true, index: true, options: [...SITE_EVENT_TYPES] },
    { name: 'path', type: 'text', required: true, index: true },
    { name: 'label', type: 'text', index: true },
    { name: 'sid', type: 'text', required: true, index: true, admin: { description: 'Random per-tab id; not linked to any person' } },
    { name: 'referrerHost', type: 'text' },
    { name: 'utmSource', type: 'text' },
    { name: 'utmMedium', type: 'text' },
    { name: 'utmCampaign', type: 'text' },
    { name: 'device', type: 'select', options: ['mobile', 'tablet', 'desktop'] },
    { name: 'country', type: 'text' },
    { name: 'locale', type: 'text' },
  ],
}
