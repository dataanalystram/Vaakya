import Link from 'next/link'
import { CtaLink } from './CtaLink'
import { Logo } from './Logo'
import { MobileNav } from './MobileNav'
import type { Doc } from './lib/data'

export function Header({ header, settings, homeHref = '/' }: { header: Doc; settings: Doc; homeHref?: string }) {
  const nav: Doc[] = header?.nav ?? []
  const signUpPath = settings?.signUpPath || '/sign-up'
  return (
    <header className="site-header">
      <div className="wrap site-header__bar">
        <Link href={homeHref} className="site-header__home" aria-label={`${settings?.siteName || 'Vaakya'} home`} prefetch={false}>
          <Logo name={settings?.siteName || 'Vaakya'} />
        </Link>
        <nav aria-label="Main" className="site-nav">
          <ul>
            {nav.map((n, i) => (
              <li key={i}>
                <CtaLink link={{ ...n, style: 'quiet' }} className="site-nav__link" arrow={false} />
              </li>
            ))}
          </ul>
        </nav>
        <div className="site-header__actions">
          <CtaLink link={header?.signIn} className="site-nav__link site-nav__signin" arrow={false} />
          <CtaLink link={header?.cta ? { ...header.cta, style: 'primary' } : null} className="btn btn--primary btn--sm" arrow={false} signUpPath={signUpPath} />
          <MobileNav nav={nav} signIn={header?.signIn} cta={header?.cta} />
        </div>
      </div>
    </header>
  )
}
