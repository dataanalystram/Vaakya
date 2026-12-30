import Link from 'next/link'
import { Icon } from './Icon'
import { isExternal } from './lib/url'

type L = { label?: string | null; href?: string | null; style?: string | null; trackAs?: string | null; newTab?: boolean | null }

/** CMS link → <Link>/<a>. data-track feeds first-party CTA analytics; sign-up links also mark the funnel start. */
export function CtaLink({ link, className, arrow, signUpPath = '/sign-up' }: { link?: L | null; className?: string; arrow?: boolean; signUpPath?: string }) {
  if (!link?.label || !link?.href) return null
  const cls = [className ?? `btn btn--${link.style || 'primary'}`].join(' ')
  const track = link.trackAs || undefined
  const funnel = link.href.startsWith(signUpPath) ? 'signup' : undefined
  const content = (
    <>
      <span>{link.label}</span>
      {arrow !== false && (link.style === 'primary' || !link.style) ? <Icon name="arrow" size={18} className="btn__arrow" /> : null}
      {link.newTab ? <span className="sr-only"> (opens in a new tab)</span> : null}
    </>
  )
  if (isExternal(link.href) || link.newTab) {
    return (
      <a className={cls} href={link.href} data-track={track} data-funnel={funnel} {...(link.newTab ? { target: '_blank', rel: 'noopener noreferrer' } : {})}>
        {content}
      </a>
    )
  }
  return (
    <Link className={cls} href={link.href} data-track={track} data-funnel={funnel} prefetch={false}>
      {content}
    </Link>
  )
}
