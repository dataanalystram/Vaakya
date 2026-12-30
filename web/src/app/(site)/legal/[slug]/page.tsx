import type { Metadata } from 'next'
import Link from 'next/link'
import { notFound } from 'next/navigation'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { RichText } from '@/components/site/RichText'
import { getBySlug, getSiteChrome, list } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { formatDate, siteOrigin } from '@/components/site/lib/url'

export const revalidate = 3600
export async function generateStaticParams() {
  return []
}
type Props = { params: Promise<{ slug: string }> }

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const d = await getBySlug('legal-pages', (await params).slug, 0)
  if (!d) return {}
  return buildMetadata(await getSiteChrome(), { title: d.title, description: d.summary, path: `/legal/${d.slug}`, meta: d.meta })
}

export default async function Legal({ params }: Props) {
  const d = await getBySlug('legal-pages', (await params).slug, 0)
  if (!d) notFound()
  const { settings } = await getSiteChrome()
  const others = (await list('legal-pages', { depth: 0, sort: 'title' })).filter((o) => o.slug !== d.slug)
  const trail = [{ name: 'Home', path: '/' }, { name: d.title, path: `/legal/${d.slug}` }]
  return (
    <article className="doc doc--legal">
      <Breadcrumbs trail={trail} />
      <header className="wrap wrap--narrow doc__head">
        <p className="eyebrow">Legal · effective {formatDate(d.effectiveDate)}</p>
        <h1 className="shead__title">{d.title}</h1>
        {d.summary ? (
          <div className="callout">
            <h2>In plain words</h2>
            <p>{d.summary}</p>
          </div>
        ) : null}
      </header>
      <div className="wrap wrap--narrow doc__body">
        <RichText data={d.content} />
        <p className="doc__meta">Last updated {formatDate(d.updatedAt)}.</p>
        {others.length ? (
          <ul className="chips">
            {others.map((o) => (
              <li key={o.id}>
                <Link href={`/legal/${o.slug}`} prefetch={false}>
                  {o.title}
                </Link>
              </li>
            ))}
          </ul>
        ) : null}
      </div>
      <JsonLd data={breadcrumbs(siteOrigin(settings), trail)} />
    </article>
  )
}
