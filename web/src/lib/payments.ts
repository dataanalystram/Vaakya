/**
 * Payment adapters — TEST-MODE STUBS ONLY. Nothing here calls Razorpay or
 * Stripe; we only verify webhook signatures (HMAC) locally and apply the
 * entitlement. Real order creation is left for a later stage behind keys.
 */
import crypto from 'node:crypto'
import type { Payload } from 'payload'
import { ensureSubscriptionSlices, grantPlan } from './minutes'

const safeEq = (a: string, b: string) => {
  const x = Buffer.from(a)
  const y = Buffer.from(b)
  return x.length === y.length && crypto.timingSafeEqual(x, y)
}

/** Razorpay: X-Razorpay-Signature = hex(HMAC_SHA256(webhook_secret, raw_body)). */
export function verifyRazorpay(rawBody: string, signature: string | null, secret: string): boolean {
  if (!signature || !secret) return false
  const expected = crypto.createHmac('sha256', secret).update(rawBody).digest('hex')
  return safeEq(expected, signature)
}

/** Stripe: header "t=<ts>,v1=<hex>"; signed payload = `${t}.${raw_body}`. */
export function verifyStripe(rawBody: string, header: string | null, secret: string, toleranceSec = 300, now = Date.now() / 1000): boolean {
  if (!header || !secret) return false
  const parts = Object.fromEntries(
    header.split(',').map((kv) => {
      const i = kv.indexOf('=')
      return [kv.slice(0, i).trim(), kv.slice(i + 1).trim()]
    }),
  )
  const t = Number(parts.t)
  if (!t || Math.abs(now - t) > toleranceSec || !parts.v1) return false
  const expected = crypto.createHmac('sha256', secret).update(`${t}.${rawBody}`).digest('hex')
  return safeEq(expected, parts.v1)
}

/** Test-mode checkout stub: returns a fake order the client would pay. */
export function createTestOrder(provider: 'razorpay' | 'stripe', planSlug: string, amountMinor: number, userId: string | number, period: 'monthly' | 'yearly' = 'monthly') {
  const id = `${provider === 'razorpay' ? 'order' : 'cs'}_test_${crypto.randomBytes(8).toString('hex')}`
  return { id, provider, planSlug, amountMinor, userId: String(userId), period, testMode: true }
}

/**
 * TEST MODE ONLY: complete a test order the way Razorpay would — build the `payment.captured`
 * webhook, sign it with RAZORPAY_WEBHOOK_SECRET and run it through the same verified handler.
 * Enabled only when PAYMENTS_TEST_MODE=1 (never in production builds).
 */
export async function simulateRazorpayPayment(payload: Payload, order: { id: string; planSlug: string; amountMinor: number; userId: string; period: string }) {
  if (process.env.PAYMENTS_TEST_MODE !== '1' || process.env.NODE_ENV === 'production') return { status: 404, body: { error: 'not available' } }
  const secret = process.env.RAZORPAY_WEBHOOK_SECRET || ''
  const body = JSON.stringify({
    event: 'payment.captured',
    payload: { payment: { entity: { id: `pay_test_${crypto.randomBytes(7).toString('hex')}`, order_id: order.id, amount: order.amountMinor, currency: 'INR', notes: { user_id: order.userId, plan_slug: order.planSlug, period: order.period } } } },
  })
  const sig = crypto.createHmac('sha256', secret).update(body).digest('hex')
  return handleWebhook(payload, 'razorpay', body, new Headers({ 'x-razorpay-signature': sig }))
}

interface Normalized {
  provider: 'razorpay' | 'stripe'
  eventKey: string
  event: string
  status: 'captured' | 'failed' | 'refunded' | 'ignored'
  amountMinor?: number
  currency?: string
  userId?: string
  planSlug?: string
  period?: 'monthly' | 'yearly'
}

function normalizeRazorpay(body: any): Normalized {
  const p = body?.payload?.payment?.entity ?? {}
  const ev: string = body?.event ?? 'unknown'
  const status = ev === 'payment.captured' ? 'captured' : ev === 'payment.failed' ? 'failed' : ev === 'refund.processed' ? 'refunded' : 'ignored'
  return {
    provider: 'razorpay',
    eventKey: `razorpay:${p.id ?? body?.id ?? crypto.randomUUID()}:${ev}`,
    event: ev,
    status,
    amountMinor: p.amount,
    currency: p.currency,
    userId: p.notes?.user_id,
    planSlug: p.notes?.plan_slug,
    period: p.notes?.period === 'yearly' ? 'yearly' : 'monthly',
  }
}

function normalizeStripe(body: any): Normalized {
  const o = body?.data?.object ?? {}
  const ev: string = body?.type ?? 'unknown'
  const status = ev === 'checkout.session.completed' ? 'captured' : ev === 'charge.refunded' ? 'refunded' : ev.endsWith('failed') ? 'failed' : 'ignored'
  return {
    provider: 'stripe',
    eventKey: `stripe:${body?.id ?? crypto.randomUUID()}`,
    event: ev,
    status,
    amountMinor: o.amount_total,
    currency: o.currency,
    userId: o.metadata?.user_id,
    planSlug: o.metadata?.plan_slug,
  }
}

export type WebhookResult = { status: number; body: Record<string, unknown> }

/** Verify, record once, and apply entitlements. */
export async function handleWebhook(
  payload: Payload,
  provider: 'razorpay' | 'stripe',
  rawBody: string,
  headers: Headers,
): Promise<WebhookResult> {
  const ok =
    provider === 'razorpay'
      ? verifyRazorpay(rawBody, headers.get('x-razorpay-signature'), process.env.RAZORPAY_WEBHOOK_SECRET || '')
      : verifyStripe(rawBody, headers.get('stripe-signature'), process.env.STRIPE_WEBHOOK_SECRET || '')
  if (!ok) return { status: 401, body: { error: 'bad signature' } }
  let body: unknown
  try {
    body = JSON.parse(rawBody)
  } catch {
    return { status: 400, body: { error: 'bad json' } }
  }
  const n = provider === 'razorpay' ? normalizeRazorpay(body) : normalizeStripe(body)
  // numeric ids on Postgres/SQLite; keep strings for other adapters
  const uid: string | number | undefined = n.userId && /^\d+$/.test(n.userId) ? Number(n.userId) : n.userId
  if (uid !== undefined) {
    const exists = await payload.find({ collection: 'users', where: { id: { equals: uid } }, limit: 1, depth: 0, overrideAccess: true })
    if (!exists.docs.length) n.userId = undefined
  }
  const dup = await payload.find({ collection: 'payments', where: { eventKey: { equals: n.eventKey } }, limit: 1, overrideAccess: true })
  if (dup.docs.length) return { status: 200, body: { ok: true, duplicate: true } }

  let planDoc: any = null
  if (n.planSlug) {
    const r = await payload.find({ collection: 'plans', where: { slug: { equals: n.planSlug } }, limit: 1, overrideAccess: true })
    planDoc = r.docs[0] ?? null
  }
  const yearly = n.period === 'yearly' && planDoc?.priceYearlyInrPaise
  const expected = provider === 'razorpay' ? (yearly ? planDoc.priceYearlyInrPaise : planDoc?.priceInrPaise) : planDoc?.priceUsdCents
  const amountOk = planDoc && n.amountMinor != null && expected != null && n.amountMinor === expected
  const apply = n.status === 'captured' && planDoc && n.userId && amountOk
  await payload.create({
    collection: 'payments',
    overrideAccess: true,
    data: {
      provider,
      eventKey: n.eventKey,
      event: n.event,
      status: n.status === 'captured' && !apply ? 'ignored' : n.status,
      amountMinor: n.amountMinor,
      currency: n.currency,
      user: (n.userId ? uid : undefined) as never,
      plan: planDoc?.id,
      testMode: true,
      raw: body as never,
    },
  })
  if (!apply) return { status: 200, body: { ok: true, applied: false } }

  const now = new Date()
  const days = yearly ? 365 : planDoc.periodDays
  const end = days ? new Date(now.getTime() + days * 86400_000) : undefined
  if (planDoc.kind !== 'topup') {
    await payload.create({
      collection: 'subscriptions',
      overrideAccess: true,
      data: {
        user: (n.userId ? uid : undefined) as never,
        plan: planDoc.id,
        status: 'active',
        billing: yearly ? 'yearly' : planDoc.kind === 'pass' ? 'once' : 'monthly',
        periodStart: now.toISOString(),
        periodEnd: end?.toISOString(),
        provider,
        providerRef: n.eventKey,
      } as never,
    })
    // add-ons (storage) don't change the user's plan
    if (planDoc.kind !== 'addon') await payload.update({ collection: 'users', id: uid!, overrideAccess: true, data: { plan: planDoc.id, planExpiresAt: end?.toISOString() } })
  }
  if (yearly) await ensureSubscriptionSlices(payload, uid!, now)
  else await grantPlan(payload, uid!, planDoc, n.eventKey, end)
  return { status: 200, body: { ok: true, applied: true } }
}
