import Link from 'next/link'
import { Icon } from '../Icon'
import { list, type Doc } from '../lib/data'
import { SectionHead } from './Sections'

const USED: Record<string, string> = { asr: 'Captions (speech to text)', llm: 'Polish & translation' }

export function ProviderCard({ p, showSteps }: { p: Doc; showSteps: boolean }) {
  return (
    <li className="prov">
      <div className="prov__head">
        <span className={`prov__kind prov__kind--${p.kind}`}>{p.kind === 'local' ? 'On your computer' : 'Your own key'}</span>
        <h3 className="prov__name">
          <Link href={`/use-your-own-ai/${p.slug}`} prefetch={false}>
            {p.name}
          </Link>
        </h3>
        <p className="prov__tag">{p.tagline}</p>
        {p.usedFor?.length ? <p className="prov__used">{p.usedFor.map((u: string) => USED[u] ?? u).join(' · ')}</p> : null}
      </div>
      {p.freeTier ? (
        <p className="prov__free">
          <strong>What&rsquo;s free: </strong>
          {p.freeTier}
        </p>
      ) : null}
      {showSteps && p.steps?.length ? (
        <ol className="prov__steps">
          {p.steps.map((s: Doc, i: number) => (
            <li key={i}>{s.text}</li>
          ))}
        </ol>
      ) : null}
      <p className="prov__more">
        <Link href={`/use-your-own-ai/${p.slug}`} prefetch={false} data-track={`byok_${p.slug}`}>
          Setup guide<span className="sr-only"> for {p.name}</span>
          <Icon name="arrow" size={16} />
        </Link>
      </p>
    </li>
  )
}

export async function ProviderDirectory({ block }: { block: Doc }) {
  const where = block.kind && block.kind !== 'all' ? { kind: { equals: block.kind } } : undefined
  const providers = await list('ai-providers', { where, sort: 'sort', depth: 0 })
  return (
    <section className="section" id={block.anchor || undefined}>
      <div className="wrap">
        <SectionHead block={block} />
        <ul className="provs">
          {providers.map((p) => (
            <ProviderCard key={p.slug} p={p} showSteps={block.showSteps !== false} />
          ))}
        </ul>
      </div>
    </section>
  )
}
