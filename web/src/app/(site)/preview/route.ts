import config from '@payload-config'
import { draftMode } from 'next/headers'
import { redirect } from 'next/navigation'
import { getPayload } from 'payload'
import { hashSecret } from '@/collections/site/preview'

/** Enter draft mode for admins (live preview iframe + "Preview" button). Only site-relative paths. */
export async function GET(req: Request) {
  const url = new URL(req.url)
  const path = url.searchParams.get('path') || '/'
  const secret = url.searchParams.get('secret') || ''
  const expected = hashSecret(process.env.PREVIEW_SECRET || process.env.PAYLOAD_SECRET || '')
  if (!path.startsWith('/') || path.startsWith('//')) return new Response('Bad path', { status: 400 })
  if (!secret || secret !== expected) return new Response('Invalid preview token', { status: 401 })
  const payload = await getPayload({ config: await config })
  const { user } = await payload.auth({ headers: req.headers })
  if ((user as { role?: string } | null)?.role !== 'admin') return new Response('Sign in to the admin to preview drafts', { status: 403 })
  ;(await draftMode()).enable()
  redirect(path)
}
