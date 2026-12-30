import Link from 'next/link'
import { Logo } from './Logo'
import type { Doc } from './lib/data'
import { isExternal } from './lib/url'

export function Footer({ footer, settings }: { footer: Doc; settings: Doc }) {
  const year = new Date().getUTCFullYear()
  const cols: Doc[] = footer?.columns ?? []
  return (
    <footer className="site-footer">
      <div className="wrap site-footer__grid">
        <div className="site-footer__brand">
          <Logo name={settings?.siteName || 'Vaakya'} />
          {footer?.tagline ? <p>{footer.tagline}</p> : null}
        </div>
        {cols.map((c, i) => (
          <nav key={i} aria-label={c.title} className="site-footer__col">
            <h2>{c.title}</h2>
            <ul>
              {(c.links ?? []).map((l: Doc, j: number) => (
                <li key={j}>
                  {isExternal(l.href) ? (
                    <a href={l.href} data-track={l.trackAs} rel="noopener noreferrer" target={l.newTab ? '_blank' : undefined}>
                      {l.label}
                    </a>
                  ) : (
                    <Link href={l.href} data-track={l.trackAs} prefetch={false}>
                      {l.label}
                    </Link>
                  )}
                </li>
              ))}
            </ul>
          </nav>
        ))}
      </div>
      <div className="wrap site-footer__base">
        <p>{(footer?.legalLine || '© {year} Vaakya').replace('{year}', String(year))}</p>
        {footer?.social?.length ? (
          <ul className="site-footer__social">
            {footer.social.map((s: Doc, i: number) => (
              <li key={i}>
                <a href={s.url} rel="noopener noreferrer me" target="_blank">
                  {s.network}
                  <span className="sr-only"> (opens in a new tab)</span>
                </a>
              </li>
            ))}
          </ul>
        ) : null}
      </div>
    </footer>
  )
}
