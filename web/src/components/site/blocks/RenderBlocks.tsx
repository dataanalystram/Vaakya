import type { Doc } from '../lib/data'
import { Hero } from './Hero'
import { PricingTable } from './Pricing'
import { ProviderDirectory } from './Providers'
import { ComparisonTable, Cta, Faq, FeatureGrid, LanguageShowcase, MediaSection, MetricsStrip, RichTextSection, StyleGallery, Steps, Testimonials } from './Sections'

export function RenderBlocks({ blocks, preview, signUpPath }: { blocks: Doc[]; preview: boolean; signUpPath?: string }) {
  return (
    <>
      {(blocks ?? []).map((b, i) => {
        const key = b.id ?? i
        switch (b.blockType) {
          case 'hero':
            return <Hero key={key} block={b} signUpPath={signUpPath} />
          case 'featureGrid':
            return <FeatureGrid key={key} block={b} />
          case 'steps':
            return <Steps key={key} block={b} />
          case 'comparisonTable':
            return <ComparisonTable key={key} block={b} />
          case 'testimonials':
            return <Testimonials key={key} block={b} preview={preview} />
          case 'faq':
            return <Faq key={key} block={b} />
          case 'cta':
            return <Cta key={key} block={b} signUpPath={signUpPath} />
          case 'pricingTable':
            return <PricingTable key={key} block={b} />
          case 'providerDirectory':
            return <ProviderDirectory key={key} block={b} />
          case 'languageShowcase':
            return <LanguageShowcase key={key} block={b} />
          case 'styleGallery':
            return <StyleGallery key={key} block={b} />
          case 'metricsStrip':
            return <MetricsStrip key={key} block={b} preview={preview} />
          case 'richText':
            return <RichTextSection key={key} block={b} />
          case 'mediaBlock':
            return <MediaSection key={key} block={b} />
          default:
            return null
        }
      })}
    </>
  )
}

/** FAQ items on a page that asked for FAQPage schema. */
export function faqItems(blocks: Doc[]): { question: string; answer: string }[] {
  return (blocks ?? []).filter((b) => b.blockType === 'faq' && b.emitSchema !== false).flatMap((b) => b.items ?? [])
}
