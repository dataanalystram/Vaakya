import type { Endpoint } from 'payload'
import { authEndpoints, readBody, reply } from './auth/endpoints'
import { projectEndpoints } from './app/projects'
import { HttpError, userOf, wrap } from './app/http'
import { accountEndpoints } from './app/account'
import { byokEndpoints } from './byok/endpoints'
import { routingEndpoints } from './app/routing-endpoints'
import { createTestOrder, handleWebhook, simulateRazorpayPayment } from './payments'
import { ensureSubscriptionSlices } from './minutes'

async function rawText(req: { text?: () => Promise<string> }): Promise<string> {
  return typeof req.text === 'function' ? await req.text() : ''
}

const billingEndpoints: Endpoint[] = [
  wrap('get', '/plans', async (req) => {
    const r = await req.payload.find({ collection: 'plans', where: { active: { equals: true } }, sort: 'sort', limit: 50, depth: 0 })
    return reply(200, { plans: r.docs })
  }),
  wrap('post', '/checkout/test-order', async (req) => {
    const u = userOf(req)
    const body = await readBody(req)
    const plans = await req.payload.find({ collection: 'plans', where: { slug: { equals: body.plan } }, limit: 1 })
    const plan = plans.docs[0]
    if (!plan || plan.kind === 'free') throw new HttpError(404, 'Unknown plan.')
    const period = body.period === 'yearly' && plan.priceYearlyInrPaise ? 'yearly' : 'monthly'
    if (plan.kind === 'addon') {
      const full = await req.payload.findByID({ collection: 'users', id: u.id, depth: 1, overrideAccess: true })
      const cur = full.plan as { kind?: string } | null
      if (!cur || cur.kind !== 'subscription') throw new HttpError(409, 'Storage add-ons need a Creator, Pro or Studio subscription.')
    }
    if (plan.oncePerAccount) {
      const used = await req.payload.find({ collection: 'subscriptions', where: { and: [{ user: { equals: u.id } }, { plan: { equals: plan.id } }] }, limit: 1, overrideAccess: true })
      if (used.docs.length) throw new HttpError(409, `${plan.name} can be bought once per account.`)
    }
    const provider = body.provider === 'stripe' ? 'stripe' : 'razorpay'
    const amount = provider === 'stripe' ? (plan.priceUsdCents ?? 0) : period === 'yearly' ? (plan.priceYearlyInrPaise as number) : plan.priceInrPaise
    return reply(200, createTestOrder(provider, plan.slug, amount, u.id, period))
  }),
  /** Test mode: pay a test order through a locally signed Razorpay webhook (PAYMENTS_TEST_MODE=1 only). */
  wrap('post', '/checkout/test-pay', async (req) => {
    const u = userOf(req)
    const b = await readBody(req)
    const order = b.order as { id: string; planSlug: string; amountMinor: number; userId: string; period: string } | undefined
    if (!order || String(order.userId) !== String(u.id)) throw new HttpError(400, 'Bad order.')
    const r = await simulateRazorpayPayment(req.payload, order)
    if (r.status === 200) await ensureSubscriptionSlices(req.payload, u.id)
    return reply(r.status, r.body)
  }),
  {
    path: '/webhooks/razorpay',
    method: 'post',
    handler: async (req) => {
      const r = await handleWebhook(req.payload, 'razorpay', await rawText(req as never), req.headers)
      return Response.json(r.body, { status: r.status })
    },
  },
  {
    path: '/webhooks/stripe',
    method: 'post',
    handler: async (req) => {
      const r = await handleWebhook(req.payload, 'stripe', await rawText(req as never), req.headers)
      return Response.json(r.body, { status: r.status })
    },
  },
]

export const endpoints: Endpoint[] = [...authEndpoints, ...projectEndpoints, ...accountEndpoints, ...byokEndpoints, ...routingEndpoints, ...billingEndpoints]
