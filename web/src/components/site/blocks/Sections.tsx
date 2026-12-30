import Link from 'next/link'
import { CtaLink } from '../CtaLink'
import { Icon } from '../Icon'
import { RichText } from '../RichText'
import { SiteImage } from '../SiteImage'
import type { Doc } from '../lib/data'

export function SectionHead({ block, as = 'h2', center }: { block: Doc; as?: 'h1' | 'h2'; center?: boolean }) {
  if (!block.heading && !block.eyebrow && !block.intro) return null
  const H = as
  return (
    <div className={'shead' + (center ? ' shead--center' : '')}>
      {block.eyebrow ? <p className="eyebrow">{block.eyebrow}</p> : null}
      {block.heading ? <H className="shead__title">{block.heading}</H> : null}
      {block.intro ? <p className="shead__intro">{block.intro}</p> : null}
    </div>
  )
}

export function FeatureGrid({ block }: { block: Doc }) {
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className={`fgrid fgrid--${block.columns || '3'}`}>
          {(block.features ?? []).map((f: Doc, i: number) => (
            <li key={i} className="fcard">
              <span className="fcard__icon">
                <Icon name={f.icon} />
              </span>
              <h3 className="fcard__title">
                {f.href ? (
                  <Link href={f.href} prefetch={false} className="fcard__link">
                    {f.title}
                  </Link>
                ) : (
                  f.title
                )}
                {f.badge ? <span className="badge">{f.badge}</span> : null}
              </h3>
              <p>{f.body}</p>
            </li>
          ))}
        </ul>
      </div>
    </section>
  )
}

export function Steps({ block }: { block: Doc }) {
  return (
    <section className="section section--rule" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ol className="steps">
          {(block.steps ?? []).map((s: Doc, i: number) => (
            <li key={i} className="step">
              <span className="step__tc" aria-hidden="true">
                00:0{i}:00
              </span>
              <h3>{s.title}</h3>
              {s.body ? <p>{s.body}</p> : null}
            </li>
          ))}
        </ol>
      </div>
    </section>
  )
}

function Cell({ v }: { v?: string }) {
  const t = (v ?? '').trim()
  if (/^yes$/i.test(t))
    return (
      <span className="tick">
        <Icon name="check" size={20} />
        <span className="sr-only">Yes</span>
      </span>
    )
  if (/^no$/i.test(t))
    return (
      <span className="nope">
        <Icon name="cross" size={18} />
        <span className="sr-only">No</span>
      </span>
    )
  return <>{t || '—'}</>
}

export function ComparisonTable({ block }: { block: Doc }) {
  const cols: Doc[] = block.columns ?? []
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <div className="ctable" role="region" aria-label={block.heading || 'Comparison'} tabIndex={0}>
          <table>
            <thead>
              <tr>
                <th scope="col">
                  <span className="sr-only">Feature</span>
                </th>
                {cols.map((c, i) => (
                  <th scope="col" key={i} className={c.highlight ? 'is-hl' : undefined}>
                    {c.label}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {(block.rows ?? []).map((r: Doc, i: number) => (
                <tr key={i}>
                  <th scope="row">{r.feature}</th>
                  {cols.map((c, j) => (
                    <td key={j} className={c.highlight ? 'is-hl' : undefined}>
                      <Cell v={r.cells?.[j]?.value} />
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {block.footnote ? <p className="footnote">{block.footnote}</p> : null}
      </div>
    </section>
  )
}

export function Testimonials({ block, preview }: { block: Doc; preview: boolean }) {
  const items: Doc[] = (block.items ?? []).filter((t: Doc) => preview || !t.isPlaceholder)
  if (!items.length) return null
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className="quotes">
          {items.map((t, i) => (
            <li key={i} className={'quote' + (t.isPlaceholder ? ' is-placeholder' : '')}>
              {t.isPlaceholder ? <span className="ph-flag">Placeholder — hidden on the live site</span> : null}
              <blockquote>
                <p>{t.quote}</p>
              </blockquote>
              <p className="quote__who">
                {t.avatar ? <SiteImage media={t.avatar} sizes="48px" className="quote__avatar" /> : null}
                <span>
                  <strong>{t.name}</strong>
                  {t.role ? <span> · {t.role}</span> : null}
                </span>
              </p>
            </li>
          ))}
        </ul>
      </div>
    </section>
  )
}

export function Faq({ block }: { block: Doc }) {
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap faq">
        <SectionHead block={block} />
        <div className="faq__list">
          {(block.items ?? []).map((q: Doc, i: number) => (
            <details key={i} className="faq__item">
              <summary>
                <span>{q.question}</span>
                <span className="faq__plus" aria-hidden="true" />
              </summary>
              <div className="faq__a">
                {String(q.answer)
                  .split(/\n{2,}/)
                  .map((p, k) => (
                    <p key={k}>{p}</p>
                  ))}
              </div>
            </details>
          ))}
        </div>
      </div>
    </section>
  )
}

export function Cta({ block, signUpPath }: { block: Doc; signUpPath?: string }) {
  return (
    <section className={`cta cta--${block.tone || 'ink'}`}>
      <div className="wrap cta__inner">
        <h2 className="cta__title">{block.heading}</h2>
        {block.body ? <p className="cta__body">{block.body}</p> : null}
        <div className="cta__btns">
          <CtaLink link={block.primary} signUpPath={signUpPath} />
          <CtaLink link={block.secondary?.label ? { ...block.secondary, style: block.secondary.style || 'secondary' } : null} signUpPath={signUpPath} />
        </div>
      </div>
    </section>
  )
}

export function LanguageShowcase({ block }: { block: Doc }) {
  return (
    <section className="section section--ink" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className="langs">
          {(block.languages ?? []).map((l: Doc, i: number) => {
            const inner = (
              <>
                <span className="langs__name">
                  {l.name}
                  <span className="langs__code">{l.code}</span>
                </span>
                <span className="langs__native" lang={l.code}>
                  {l.native}
                </span>
                {l.roman ? <span className="langs__roman">{l.roman}</span> : null}
              </>
            )
            return (
              <li key={i} className="langs__item">
                {l.href ? (
                  <Link href={l.href} prefetch={false} className="langs__link">
                    {inner}
                  </Link>
                ) : (
                  inner
                )}
              </li>
            )
          })}
        </ul>
        {block.footnote ? <p className="footnote">{block.footnote}</p> : null}
      </div>
    </section>
  )
}

export function StyleGallery({ block }: { block: Doc }) {
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className="styles">
          {(block.styles ?? []).map((s: Doc, i: number) => {
            const words = String(s.sample).split(' ')
            return (
              <li key={i} className="style">
                <div className={`style__stage look-${s.look}`} aria-hidden="true">
                  <span className="style__text">
                    {words.map((w, k) => (
                      <span key={k} className={k === Math.min(1, words.length - 1) ? 'w is-active' : 'w'}>
                        {w}{' '}
                      </span>
                    ))}
                  </span>
                </div>
                <p className="style__name">
                  {s.name}
                  {s.group ? <span>{s.group}</span> : null}
                </p>
              </li>
            )
          })}
        </ul>
        {block.footnote ? <p className="footnote">{block.footnote}</p> : null}
      </div>
    </section>
  )
}

export function MetricsStrip({ block, preview }: { block: Doc; preview: boolean }) {
  const items: Doc[] = (block.items ?? []).filter((m: Doc) => preview || !m.isPlaceholder)
  if (!items.length) return null
  return (
    <section className="metrics" aria-label={block.heading || 'Measured numbers'}>
      <div className="wrap">
        {block.heading ? <h2 className="metrics__title">{block.heading}</h2> : null}
        <dl className="metrics__list">
          {items.map((m, i) => (
            <div key={i} className={'metric' + (m.isPlaceholder ? ' is-placeholder' : '')}>
              <dt>{m.label}</dt>
              <dd className="metric__value">{m.value}</dd>
              <dd className="metric__src">
                {m.isPlaceholder ? <strong>Placeholder · </strong> : null}
                {m.sourceUrl ? <a href={m.sourceUrl}>{m.source}</a> : m.source}
              </dd>
            </div>
          ))}
        </dl>
        {block.footnote ? <p className="footnote">{block.footnote}</p> : null}
      </div>
    </section>
  )
}

export function RichTextSection({ block }: { block: Doc }) {
  return (
    <section className="section section--tight" id={block.anchor || undefined}>
      <div className={`wrap ${block.width === 'wide' ? '' : 'wrap--narrow'}`}>
        <RichText data={block.content} />
      </div>
    </section>
  )
}

export function MediaSection({ block }: { block: Doc }) {
  return (
    <section className="section section--tight">
      <figure className={`wrap media media--${block.size || 'wide'}`}>
        <SiteImage media={block.media} />
        {block.caption ? <figcaption>{block.caption}</figcaption> : null}
      </figure>
    </section>
  )
}
