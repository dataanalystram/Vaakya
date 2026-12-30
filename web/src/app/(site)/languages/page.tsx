import type { Metadata } from 'next'
import Link from 'next/link'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { JsonLd } from '@/components/site/JsonLd'
import { getSiteChrome, list } from '@/components/site/lib/data'
import { breadcrumbs } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { siteOrigin } from '@/components/site/lib/url'

/** ISO codes of non-Indian languages; everything else is listed under Indian languages. */
const WORLD_ISO = new Set(['en', 'es', 'ar', 'pt', 'fr', 'id', 'de', 'ja', 'ru', 'tr', 'vi', 'zh'])

export const revalidate = 3600

export async function generateMetadata(): Promise<Metadata> {
  return buildMetadata(await getSiteChrome(), {
    title: 'Captions in Indian and world languages',
    description: 'Hindi, Tamil, Telugu, Bengali, Marathi and more in native script, Roman script (Hinglish, Tanglish…) or both — plus Spanish, Arabic, Portuguese, French and Indonesian.',
    path: '/languages',
  })
}

export default async function Languages() {
  const [pages, { settings }] = await Promise.all([list('language-pages', { where: { locale: { equals: 'en' } }, sort: 'language', depth: 0 }), getSiteChrome()])
  const trail = [{ name: 'Home', path: '/' }, { name: 'Languages', path: '/languages' }]
  const groups = [
    { id: 'indian-languages', title: 'Indian languages', items: pages.filter((p) => !WORLD_ISO.has(String(p.iso))) },
    { id: 'world-languages', title: 'World languages', items: pages.filter((p) => WORLD_ISO.has(String(p.iso))) },
  ]
  return (
    <>
      <Breadcrumbs trail={trail} />
      <section className="section section--tight">
        <div className="wrap">
          <div className="shead">
            <p className="eyebrow">Languages</p>
            <h1 className="shead__title">Your language, your script</h1>
            <p className="shead__intro">Pick native script, Roman script the way people actually type it, or both at once from the same transcription.</p>
          </div>
          {groups.map((g) =>
            g.items.length ? (
              <div key={g.id} className="lang-group">
                <h2 className="shead__title shead__title--sm" id={g.id}>
                  {g.title}
                </h2>
                <ul className="lang-index">
                  {g.items.map((p) => (
                    <li key={p.id}>
                      <Link href={`/languages/${p.slug}`} prefetch={false} className="lang-index__link">
                        <span className="lang-index__native" lang={p.iso} dir="auto">
                          {p.nativeName || p.language}
                        </span>
                        <span className="lang-index__name">{p.headline}</span>
                      </Link>
                    </li>
                  ))}
                </ul>
              </div>
            ) : null,
          )}
        </div>
      </section>
      <JsonLd data={breadcrumbs(siteOrigin(settings), trail)} />
    </>
  )
}
