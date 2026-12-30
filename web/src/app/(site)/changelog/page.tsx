import type { Metadata } from 'next'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { RichText } from '@/components/site/RichText'
import { getSiteChrome, list } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { formatDate, iso, siteOrigin } from '@/components/site/lib/url'

export const revalidate = 3600

export async function generateMetadata(): Promise<Metadata> {
  return buildMetadata(await getSiteChrome(), { title: 'Changelog', description: 'What changed in Vaakya, release by release.', path: '/changelog' })
}

export default async function ChangelogPage() {
  const [entries, { settings }] = await Promise.all([list('changelog', { sort: '-date', limit: 100, depth: 0 }), getSiteChrome()])
  const trail = [{ name: 'Home', path: '/' }, { name: 'Changelog', path: '/changelog' }]
  return (
    <>
      <Breadcrumbs trail={trail} />
      <section className="section section--tight">
        <div className="wrap wrap--narrow">
          <div className="shead">
            <p className="eyebrow">Changelog</p>
            <h1 className="shead__title">What&rsquo;s new</h1>
            <p className="shead__intro">Every release, newest first. Honest about what is done and what is next.</p>
          </div>
          <ol className="log">
            {entries.map((e) => (
              <li key={e.id} className="log__entry" id={`v${String(e.version).replace(/\./g, '-')}`}>
                <p className="log__meta">
                  <span className="log__ver">v{e.version}</span>
                  <time dateTime={iso(e.date)}>{formatDate(e.date)}</time>
                  {(e.tags ?? []).map((t: string) => (
                    <span key={t} className={`tag tag--${t}`}>
                      {t}
                    </span>
                  ))}
                </p>
                <h2 className="log__title">{e.title}</h2>
                <p>{e.summary}</p>
                {e.body ? <RichText data={e.body} /> : null}
              </li>
            ))}
          </ol>
        </div>
      </section>
      <JsonLd data={breadcrumbs(siteOrigin(settings), trail)} />
    </>
  )
}
