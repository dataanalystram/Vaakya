import Link from 'next/link'
import { Icon } from '../Icon'
import { getPlans, type Doc } from '../lib/data'
import { formatInr } from '../lib/url'
import { SectionHead } from './Sections'

function period(p: Doc) {
  if (p.kind === 'topup') return 'one-time, never expires'
  if (p.kind === 'free') return 'every month'
  if (p.kind === 'subscription') return p.periodDays === 30 ? 'per month' : `per ${p.periodDays} days`
  return p.periodDays ? `for ${p.periodDays} days` : ''
}

function perks(p: Doc): string[] {
  // Storage add-on (deploy/plan_limits.json "storage100": requires any paid subscription, stackable up to 4)
  if (p.kind === 'addon') {
    const out = [`+${p.storageGb} GB cloud storage on top of your plan`, 'Needs any paid subscription']
    if (p.stackableMax) out.push(`Stack up to ${p.stackableMax} at once`)
    out.push('Adds no minutes')
    return out
  }
  const out = [`${p.minutes} minutes${p.kind === 'topup' ? ' added' : ''} — captions and Auto Trim share them`]
  if (p.kind !== 'topup') {
    out.push(`Export up to ${p.maxHeight >= 2160 ? '4K' : `${p.maxHeight}p`}${p.maxFps >= 60 ? ' at 60 fps' : ''}`)
    out.push(p.watermark ? 'Small watermark' : 'No watermark')
    if (p.subtitleExport) out.push('SRT, VTT and ASS subtitle files')
    if (p.storageGb) out.push(`${p.storageGb} GB cloud storage${p.retentionDays ? `, projects kept ${p.retentionDays} days` : ''}`)
    if (p.customFonts) out.push(`${p.customFonts} custom font${p.customFonts > 1 ? 's' : ''}`)
    if (p.byokFairUseMinutes) out.push(`Up to ${p.byokFairUseMinutes} min a month on your own AI key`)
    if (p.devices) out.push(`Signed in on ${p.devices} devices`)
    if (p.oncePerAccount) out.push('Once per account')
  }
  return out
}

/** Plans come straight from the billing collection, so the page never drifts from what checkout charges. */
export async function PricingTable({ block }: { block: Doc }) {
  const all = await getPlans()
  const plans = all.filter((p) => (block.show === 'subscriptions' ? p.kind === 'subscription' || p.kind === 'free' : block.show === 'passes' ? p.kind === 'pass' || p.kind === 'topup' : true))
  const href = block.ctaHref || '/sign-up'
  return (
    <section className="section" id={block.anchor || 'plans'}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className="plans">
          {plans.map((p) => (
            <li key={p.slug} className={'plan' + (p.highlight ? ' plan--hl' : '') + ` plan--${p.kind}`}>
              {p.highlight ? <span className="plan__flag">Most picked</span> : null}
              <h3 className="plan__name">{p.name}</h3>
              {p.tagline ? <p className="plan__tag">{p.tagline}</p> : null}
              <p className="plan__price">
                <span className="plan__amount">{p.priceInrPaise === 0 ? '₹0' : formatInr(p.priceInrPaise)}</span>
                <span className="plan__per">{period(p)}</span>
              </p>
              {p.priceYearlyInrPaise ? <p className="plan__yearly">or {formatInr(p.priceYearlyInrPaise)} a year</p> : null}
              <ul className="plan__perks">
                {perks(p).map((t) => (
                  <li key={t}>
                    <Icon name="check" size={18} />
                    {t}
                  </li>
                ))}
              </ul>
              <Link className={'btn ' + (p.highlight ? 'btn--primary' : 'btn--secondary') + ' plan__cta'} href={`${href}${href.includes('?') ? '&' : '?'}plan=${encodeURIComponent(p.slug)}`} data-track={`pricing_${p.slug}`} data-funnel="signup" prefetch={false}>
                {p.kind === 'free' ? 'Start free' : block.ctaLabel || 'Choose plan'}
                <span className="sr-only"> — {p.name}</span>
              </Link>
            </li>
          ))}
        </ul>
        {block.byokNote ? (
          <p className="plans__byok">
            <Icon name="key" size={20} />
            <span>
              {block.byokNote}{' '}
              <Link href={block.byokHref || '/use-your-own-ai'} data-track="pricing_byok" prefetch={false}>
                How it works
              </Link>
            </span>
          </p>
        ) : null}
        {block.footnote ? <p className="footnote">{block.footnote}</p> : null}
      </div>
    </section>
  )
}
