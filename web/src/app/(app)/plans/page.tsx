import { headers } from 'next/headers'
import { permanentRedirect } from 'next/navigation'
import { getPayload } from 'payload'
import config from '@payload-config'
import { sessionFromHeaders } from '@/lib/auth/session'
import PlansClient from './plans-client'

/**
 * /plans is the signed-in plan picker. Signed-out visitors (no live session cookie) get a permanent
 * redirect (308) to the public /pricing page instead of a sign-in wall.
 */
export const dynamic = 'force-dynamic'

export default async function Page() {
  const h = await headers()
  let signedIn = false
  try {
    const payload = await getPayload({ config })
    signedIn = Boolean(await sessionFromHeaders(payload, h))
  } catch {
    signedIn = false
  }
  if (!signedIn) permanentRedirect('/pricing')
  return <PlansClient />
}
