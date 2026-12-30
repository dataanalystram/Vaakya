import type { Metadata } from 'next'
import Link from 'next/link'
import { notFound } from 'next/navigation'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { Icon } from '@/components/site/Icon'
import { JsonLd } from '@/components/site/JsonLd'
import { getBySlug, getSiteChrome, list, type Doc } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { formatDate, siteOrigin } from '@/components/site/lib/url'

export const revalidate = 3600
export async function generateStaticParams() {
  return []
}
type Props = { params: Promise<{ provider: string }> }

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const p = await getBySlug('ai-providers', (await params).provider, 0)
  if (!p) return {}
  return buildMetadata(await getSiteChrome(), {
    title: `Use Vaakya with ${p.name}`,
    description: `${p.tagline} Set it up in a few steps.`,
    path: `/use-your-own-ai/${p.slug}`,
    meta: p.meta,
  })
}

const USED: Record<string, string> = { asr: 'turning speech into captions', llm: 'polishing and translating caption text' }

function howTo(p: Doc, origin: string) {
  return {
    '@context': 'https://schema.org',
    '@type': 'HowTo',
    name: `Connect ${p.name} to Vaakya`,
    step: (p.steps ?? []).map((s: Doc, i: number) => ({ '@type': 'HowToStep', position: i + 1, text: s.text })),
    url: `${origin}/use-your-own-ai/${p.slug}`,
  }
}

export default async function ProviderPage({ params }: Props) {
  const p = await getBySlug('ai-providers', (await params).provider, 0)
  if (!p) notFound()
  const { settings } = await getSiteChrome()
  const origin = siteOrigin(settings)
  const others = (await list('ai-providers', { sort: 'sort', depth: 0 })).filter((o) => o.slug !== p.slug)
  const trail = [
    { name: 'Home', path: '/' },
    { name: 'Use your own AI', path: '/use-your-own-ai' },
    { name: p.name, path: `/use-your-own-ai/${p.slug}` },
  ]
  return (
    <article className="doc">
      <Breadcrumbs trail={trail} />
      <header className="wrap wrap--narrow doc__head">
        <p className="eyebrow">{p.kind === 'local' ? 'Runs on your computer' : 'Bring your own key'}</p>
        <h1 className="shead__title">Use Vaakya with {p.name}</h1>
        <p className="shead__intro">{p.tagline}</p>
      </header>
      <div className="wrap wrap--narrow doc__body">
        {p.usedFor?.length ? (
          <p>
            <strong>Good for:</strong> {p.usedFor.map((u: string) => USED[u] ?? u).join(' and ')}.
            {p.goodFor ? ` ${p.goodFor}` : ''}
          </p>
        ) : null}
        {p.freeTier ? (
          <div className="callout">
            <h2>What&rsquo;s free</h2>
            <p>{p.freeTier}</p>
          </div>
        ) : null}
        <h2>Set it up</h2>
        <ol className="howto">
          {(p.steps ?? []).map((s: Doc, i: number) => (
            <li key={i}>{s.text}</li>
          ))}
        </ol>
        {p.getKeyUrl ? (
          <p>
            <a className="btn btn--secondary" href={p.getKeyUrl} target="_blank" rel="noopener noreferrer" data-track={`byok_out_${p.slug}`}>
              {p.kind === 'local' ? `Get ${p.name}` : `Open ${p.name}`}
              <Icon name="external" size={16} />
              <span className="sr-only"> (opens in a new tab)</span>
            </a>
          </p>
        ) : null}
        {p.watchOut ? (
          <>
            <h2>Good to know</h2>
            <p>{p.watchOut}</p>
          </>
        ) : null}
        <p className="doc__meta">
          {p.factsCheckedOn ? `Facts checked ${formatDate(p.factsCheckedOn)}. ` : ''}
          Free tiers and prices are set by {p.name} and can change — check their page before you rely on them.
          {p.needsReview ? ' (This entry is waiting for a fact check.)' : ''}
        </p>
        <h2>Other options</h2>
        <ul className="chips">
          {others.map((o) => (
            <li key={o.slug}>
              <Link href={`/use-your-own-ai/${o.slug}`} prefetch={false}>
                {o.name}
              </Link>
            </li>
          ))}
          <li>
            <Link href="/use-your-own-ai" prefetch={false}>
              All options
            </Link>
          </li>
        </ul>
      </div>
      <JsonLd data={[breadcrumbs(origin, trail), ...(p.steps?.length ? [howTo(p, origin)] : [])]} />
    </article>
  )
}
