import { CtaLink } from '../CtaLink'
import { SiteImage } from '../SiteImage'
import type { Doc } from '../lib/data'

/** BCP-47 code for a demo line's language label (English or native name); undefined when unknown. */
const ISO: Record<string, string> = { hindi: 'hi', 'हिन्दी': 'hi', 'हिंदी': 'hi', tamil: 'ta', 'தமிழ்': 'ta', telugu: 'te', 'తెలుగు': 'te', bengali: 'bn', 'বাংলা': 'bn', marathi: 'mr', 'मराठी': 'mr', gujarati: 'gu', kannada: 'kn', malayalam: 'ml', punjabi: 'pa', odia: 'or', urdu: 'ur', assamese: 'as', nepali: 'ne', sanskrit: 'sa', english: 'en', spanish: 'es', arabic: 'ar', portuguese: 'pt', french: 'fr', indonesian: 'id' }
const isoFor = (name?: string) => (name ? ISO[name.trim().toLowerCase()] : undefined)

/** Caption demo: a 9:16 frame cycling CMS lines (CSS only; static under prefers-reduced-motion). */
function CaptionDemo({ lines }: { lines: Doc[] }) {
  const list = lines.slice(0, 6)
  return (
    <figure className="demo" aria-label="Example: the same caption in several languages, in native script and Roman script">
      <div className="demo__frame">
        <div className="demo__scene" aria-hidden="true">
          <span className="demo__sun" />
          <span className="demo__hill" />
        </div>
        <span className="demo__rec" aria-hidden="true">
          <i /> REC 00:00:12:04
        </span>
        <ol className="demo__lines" style={{ ['--n' as string]: list.length }}>
          {list.map((l, i) => (
            <li key={i} className="demo__line" style={{ ['--i' as string]: i }}>
              <span className="demo__lang">{l.language}</span>
              <span className="demo__native" lang={isoFor(l.language)} dir="auto">
                {l.native}
              </span>
              {l.roman ? <span className="demo__roman">{l.roman}</span> : null}
            </li>
          ))}
        </ol>
      </div>
      <figcaption className="demo__cap">Native script and Roman script, from one transcription.</figcaption>
    </figure>
  )
}

export function Hero({ block, signUpPath }: { block: Doc; signUpPath?: string }) {
  return (
    <section className="hero">
      <div className="wrap hero__grid">
        <div className="hero__copy">
          {block.eyebrow ? <p className="eyebrow">{block.eyebrow}</p> : null}
          <h1 className="hero__title">
            <span>{block.heading}</span>
            {block.headingAccent ? <em className="accent">{block.headingAccent}</em> : null}
          </h1>
          {block.subheading ? <p className="hero__sub">{block.subheading}</p> : null}
          <div className="hero__ctas">
            <CtaLink link={block.primaryCta} signUpPath={signUpPath} />
            <CtaLink link={block.secondaryCta ? { ...block.secondaryCta, style: block.secondaryCta.style || 'secondary' } : null} signUpPath={signUpPath} />
          </div>
          {block.note ? <p className="hero__note">{block.note}</p> : null}
        </div>
        <div className="hero__visual">
          {block.visual === 'media' ? <SiteImage media={block.media} priority sizes="(min-width: 1024px) 40vw, 100vw" /> : null}
          {block.visual === 'caption-demo' && block.demoLines?.length ? <CaptionDemo lines={block.demoLines} /> : null}
        </div>
      </div>
    </section>
  )
}
