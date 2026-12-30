import type { Metadata } from 'next'
import Link from 'next/link'
import { notFound } from 'next/navigation'
import { Breadcrumbs } from '@/components/site/Breadcrumbs'
import { CtaLink } from '@/components/site/CtaLink'
import { JsonLd } from '@/components/site/JsonLd'
import { getLanguagePage, getSiteChrome, getTranslations, type Doc } from '@/components/site/lib/data'
import { breadcrumbs, faqPage } from '@/components/site/lib/jsonld'
import { buildMetadata } from '@/components/site/lib/seo'
import { siteOrigin } from '@/components/site/lib/url'
import { sitePath } from '@/collections/site/locales'

export const revalidate = 3600
export async function generateStaticParams() {
  return []
}
type Props = { params: Promise<{ slug: string }> }

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const d = await getLanguagePage((await params).slug)
  if (!d) return {}
  const tr = await getTranslations('language-pages', d.translationKey)
  return buildMetadata(await getSiteChrome(), {
    title: d.headline,
    description: d.intro,
    path: `/languages/${d.slug}`,
    meta: d.meta,
    alternates: tr.map((t) => ({ locale: t.locale, path: sitePath(t.slug, t.locale, 'languages') })),
  })
}

const MODE: Record<string, string> = { native: 'Native script', roman: 'Roman script', both: 'Native + Roman' }

export default async function LanguagePage({ params }: Props) {
  const d = await getLanguagePage((await params).slug)
  if (!d) notFound()
  const { settings } = await getSiteChrome()
  const origin = siteOrigin(settings)
  const signUp = settings.signUpPath || '/sign-up'
  const trail = [{ name: 'Home', path: '/' }, { name: 'Languages', path: '/languages' }, { name: d.language, path: `/languages/${d.slug}` }]
  const related: Doc[] = (d.related ?? []).filter((r: unknown) => r && typeof r === 'object' && (r as Doc)._status !== 'draft')
  return (
    <article className="doc">
      <Breadcrumbs trail={trail} />
      <header className="section section--tight">
        <div className="wrap lang-hero">
          <div>
            <p className="eyebrow">
              {d.language}
              {d.script && d.script !== d.language ? ` · ${d.script}` : ''} · {MODE[d.mode] ?? d.mode}
            </p>
            <h1 className="shead__title">{d.headline}</h1>
            <p className="shead__intro">{d.intro}</p>
            <div className="hero__ctas">
              <CtaLink link={{ label: `Caption ${/^[AEIOU]/.test(d.language) ? 'an' : 'a'} ${d.language} video free`, href: `${signUp}?lang=${d.iso}`, trackAs: `lang_${d.slug}_cta` }} signUpPath={signUp} />
            </div>
          </div>
          {d.samples?.length ? (
            <figure className="samples" aria-label={`Example ${d.language} caption lines`}>
              <ul>
                {d.samples.map((s: Doc, i: number) => (
                  <li key={i}>
                    <span className="samples__native" lang={d.iso} dir="auto">
                      {s.native}
                    </span>
                    {s.roman ? <span className="samples__roman">{s.roman}</span> : null}
                    {s.english ? <span className="samples__en">“{s.english}”</span> : null}
                  </li>
                ))}
              </ul>
              <figcaption>{d.samples.some((s: Doc) => s.roman) ? 'Same line, native script and Roman script.' : `Example ${d.language} caption lines, with English meaning.`}</figcaption>
            </figure>
          ) : null}
        </div>
      </header>
      {d.useCases?.length ? (
        <section className="section section--tight">
          <div className="wrap">
            <h2 className="shead__title shead__title--sm">Made for</h2>
            <ul className="fgrid fgrid--3">
              {d.useCases.map((u: Doc, i: number) => (
                <li key={i} className="fcard">
                  <h3 className="fcard__title">{u.title}</h3>
                  <p>{u.body}</p>
                </li>
              ))}
            </ul>
          </div>
        </section>
      ) : null}
      {d.quality?.statement ? (
        <section className="section section--tight">
          <div className="wrap wrap--narrow">
            <div className="callout">
              <h2>Where accuracy stands</h2>
              <p>{d.quality.statement}</p>
              {d.quality.source ? <p className="doc__meta">Source: {d.quality.source}</p> : null}
            </div>
          </div>
        </section>
      ) : null}
      {d.faqs?.length ? (
        <section className="section section--tight">
          <div className="wrap faq">
            <h2 className="shead__title shead__title--sm">{d.language} captions — questions</h2>
            <div className="faq__list">
              {d.faqs.map((q: Doc, i: number) => (
                <details key={i} className="faq__item">
                  <summary>
                    <span>{q.question}</span>
                    <span className="faq__plus" aria-hidden="true" />
                  </summary>
                  <div className="faq__a">
                    <p>{q.answer}</p>
                  </div>
                </details>
              ))}
            </div>
          </div>
        </section>
      ) : null}
      {related.length ? (
        <section className="section section--tight">
          <div className="wrap">
            <h2 className="shead__title shead__title--sm">Related languages</h2>
            <ul className="chips">
              {related.map((r) => (
                <li key={r.id}>
                  <Link href={`/languages/${r.slug}`} prefetch={false}>
                    {r.headline}
                  </Link>
                </li>
              ))}
            </ul>
          </div>
        </section>
      ) : null}
      <JsonLd data={[breadcrumbs(origin, trail), ...(d.faqs?.length ? [faqPage(d.faqs)] : [])]} />
    </article>
  )
}
