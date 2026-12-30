import config from '@payload-config'
import { getPayload } from 'payload'
import { buildRobots } from '@/components/site/lib/sitemap'

export const revalidate = 3600

/** robots.txt from the SEO defaults global (route handler: metadata robots.ts is not picked up inside a route group). */
export async function GET() {
  const r = await buildRobots(await getPayload({ config: await config }))
  const lines: string[] = []
  for (const rule of Array.isArray(r.rules) ? r.rules : [r.rules]) {
    lines.push(`User-agent: ${rule.userAgent ?? '*'}`)
    for (const a of [rule.allow ?? []].flat()) lines.push(`Allow: ${a}`)
    for (const d of [rule.disallow ?? []].flat()) lines.push(`Disallow: ${d}`)
    lines.push('')
  }
  for (const s of [r.sitemap ?? []].flat()) lines.push(`Sitemap: ${s}`)
  return new Response(lines.join('\n') + '\n', { headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'public, max-age=0, s-maxage=3600, stale-while-revalidate=86400' } })
}
