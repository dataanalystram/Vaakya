import type { Block, Field } from 'payload'
import { linkFields, linkGroup } from '../fields/link'
import { placeholderField } from '../fields/placeholder'

const heading = (name = 'heading', required = false): Field => ({ name, type: 'text', required })
const eyebrow: Field = { name: 'eyebrow', type: 'text', admin: { description: 'Small label above the heading' } }
const intro: Field = { name: 'intro', type: 'textarea' }
const anchor: Field = { name: 'anchor', type: 'text', admin: { description: 'Optional #anchor id for in-page links' }, validate: (v: unknown) => !v || /^[a-z0-9-]+$/.test(String(v)) || 'lowercase-hyphen id' }

export const ICONS = ['captions', 'script', 'trim', 'styles', 'fonts', 'export', 'devices', 'privacy', 'speed', 'timeline', 'music', 'key', 'cloud', 'help', 'mcp', 'languages', 'search'] as const

export const HeroBlock: Block = {
  slug: 'hero',
  interfaceName: 'HeroBlock',
  labels: { singular: 'Hero', plural: 'Heroes' },
  fields: [
    eyebrow,
    { name: 'heading', type: 'text', required: true },
    { name: 'headingAccent', type: 'text', admin: { description: 'Second line set in the italic accent face' } },
    { name: 'subheading', type: 'textarea' },
    { name: 'primaryCta', type: 'group', fields: linkFields().map((f) => ('required' in f ? { ...f, required: false } : f)) as Field[] },
    { name: 'secondaryCta', type: 'group', fields: linkFields().map((f) => ('required' in f ? { ...f, required: false } : f)) as Field[] },
    { name: 'note', type: 'text', admin: { description: 'Small reassurance line under the buttons' } },
    { name: 'visual', type: 'select', defaultValue: 'caption-demo', options: [{ label: 'Live caption demo', value: 'caption-demo' }, { label: 'Image', value: 'media' }, { label: 'None', value: 'none' }] },
    { name: 'media', type: 'upload', relationTo: 'site-media', admin: { condition: (_, s) => s?.visual === 'media' } },
    {
      name: 'demoLines',
      type: 'array',
      admin: { condition: (_, s) => s?.visual === 'caption-demo', description: 'Lines cycled in the demo frame' },
      fields: [
        { name: 'language', type: 'text', required: true },
        { name: 'native', type: 'text', required: true },
        { name: 'roman', type: 'text' },
      ],
    },
  ],
}

export const FeatureGridBlock: Block = {
  slug: 'featureGrid',
  interfaceName: 'FeatureGridBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    { name: 'columns', type: 'select', defaultValue: '3', options: ['2', '3'] },
    {
      name: 'features',
      type: 'array',
      minRows: 1,
      fields: [
        { name: 'icon', type: 'select', options: [...ICONS], defaultValue: 'captions' },
        { name: 'title', type: 'text', required: true },
        { name: 'body', type: 'textarea', required: true },
        { name: 'badge', type: 'text' },
        { name: 'href', type: 'text' },
      ],
    },
  ],
}

export const StepsBlock: Block = {
  slug: 'steps',
  interfaceName: 'StepsBlock',
  fields: [anchor, eyebrow, heading(), intro, { name: 'steps', type: 'array', minRows: 1, fields: [{ name: 'title', type: 'text', required: true }, { name: 'body', type: 'textarea' }] }],
}

export const ComparisonTableBlock: Block = {
  slug: 'comparisonTable',
  interfaceName: 'ComparisonTableBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    { name: 'columns', type: 'array', minRows: 1, fields: [{ name: 'label', type: 'text', required: true }, { name: 'highlight', type: 'checkbox' }] },
    {
      name: 'rows',
      type: 'array',
      fields: [
        { name: 'feature', type: 'text', required: true },
        { name: 'cells', type: 'array', fields: [{ name: 'value', type: 'text', admin: { description: '"yes" / "no" render as icons; anything else as text' } }] },
      ],
    },
    { name: 'footnote', type: 'textarea' },
  ],
}

export const TestimonialsBlock: Block = {
  slug: 'testimonials',
  interfaceName: 'TestimonialsBlock',
  fields: [
    anchor,
    heading(),
    {
      name: 'items',
      type: 'array',
      fields: [
        { name: 'quote', type: 'textarea', required: true },
        { name: 'name', type: 'text', required: true },
        { name: 'role', type: 'text' },
        { name: 'avatar', type: 'upload', relationTo: 'site-media' },
        placeholderField,
      ],
    },
  ],
}

export const FaqBlock: Block = {
  slug: 'faq',
  interfaceName: 'FaqBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    { name: 'items', type: 'array', minRows: 1, fields: [{ name: 'question', type: 'text', required: true }, { name: 'answer', type: 'textarea', required: true }] },
    { name: 'emitSchema', type: 'checkbox', defaultValue: true, admin: { description: 'Add FAQPage structured data (only one FAQ block per page should)' } },
  ],
}

export const CtaBlock: Block = {
  slug: 'cta',
  interfaceName: 'CtaBlock',
  fields: [
    heading('heading', true),
    { name: 'body', type: 'textarea' },
    linkGroup('primary', 'Primary button'),
    linkGroup('secondary', 'Secondary button'),
    { name: 'tone', type: 'select', defaultValue: 'ink', options: ['ink', 'saffron', 'paper'] },
  ],
}

export const PricingTableBlock: Block = {
  slug: 'pricingTable',
  interfaceName: 'PricingTableBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    { name: 'show', type: 'select', defaultValue: 'all', options: ['all', 'subscriptions', 'passes'] },
    { name: 'ctaLabel', type: 'text', defaultValue: 'Choose plan' },
    { name: 'ctaHref', type: 'text', defaultValue: '/sign-up', admin: { description: '?plan=<slug> is appended' } },
    { name: 'footnote', type: 'textarea' },
    { name: 'byokNote', type: 'textarea', admin: { description: 'Line about using your own AI key / local models' } },
    { name: 'byokHref', type: 'text', defaultValue: '/use-your-own-ai' },
  ],
}

export const LanguageShowcaseBlock: Block = {
  slug: 'languageShowcase',
  interfaceName: 'LanguageShowcaseBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    {
      name: 'languages',
      type: 'array',
      fields: [
        { name: 'name', type: 'text', required: true },
        { name: 'code', type: 'text', required: true },
        { name: 'native', type: 'text', required: true, admin: { description: 'Sample line in native script' } },
        { name: 'roman', type: 'text', admin: { description: 'Same line in Roman script' } },
        { name: 'href', type: 'text' },
      ],
    },
    { name: 'footnote', type: 'text' },
  ],
}

export const STYLE_LOOKS = ['marker', 'neon', 'duotone', 'typewriter', 'earth', 'outline', 'pill', 'spectrum', 'serif', 'stack'] as const
export const StyleGalleryBlock: Block = {
  slug: 'styleGallery',
  interfaceName: 'StyleGalleryBlock',
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    {
      name: 'styles',
      type: 'array',
      fields: [
        { name: 'name', type: 'text', required: true },
        { name: 'group', type: 'text' },
        { name: 'look', type: 'select', options: [...STYLE_LOOKS], required: true },
        { name: 'sample', type: 'text', required: true },
      ],
    },
    { name: 'footnote', type: 'text' },
  ],
}

export const MetricsStripBlock: Block = {
  slug: 'metricsStrip',
  interfaceName: 'MetricsStripBlock',
  fields: [
    heading(),
    {
      name: 'items',
      type: 'array',
      fields: [
        { name: 'value', type: 'text', required: true },
        { name: 'label', type: 'text', required: true },
        { name: 'source', type: 'text', required: true, admin: { description: 'Where the number comes from (shown as a footnote). Never invent.' } },
        { name: 'sourceUrl', type: 'text' },
        { name: 'measuredOn', type: 'date' },
        placeholderField,
      ],
    },
    { name: 'footnote', type: 'textarea' },
  ],
}

export const RichTextBlock: Block = {
  slug: 'richText',
  interfaceName: 'RichTextBlock',
  fields: [anchor, { name: 'content', type: 'richText', required: true }, { name: 'width', type: 'select', defaultValue: 'narrow', options: ['narrow', 'wide'] }],
}

export const MediaBlock: Block = {
  slug: 'mediaBlock',
  interfaceName: 'MediaBlock',
  fields: [{ name: 'media', type: 'upload', relationTo: 'site-media', required: true }, { name: 'caption', type: 'text' }, { name: 'size', type: 'select', defaultValue: 'wide', options: ['narrow', 'wide', 'full'] }],
}

export const ProviderDirectoryBlock: Block = {
  slug: 'providerDirectory',
  interfaceName: 'ProviderDirectoryBlock',
  labels: { singular: 'AI provider directory', plural: 'AI provider directories' },
  fields: [
    anchor,
    eyebrow,
    heading(),
    intro,
    { name: 'kind', type: 'select', defaultValue: 'all', options: ['all', 'cloud', 'local'] },
    { name: 'showSteps', type: 'checkbox', defaultValue: true },
  ],
}

export const PAGE_BLOCKS: Block[] = [
  HeroBlock,
  MetricsStripBlock,
  FeatureGridBlock,
  StepsBlock,
  LanguageShowcaseBlock,
  StyleGalleryBlock,
  ComparisonTableBlock,
  PricingTableBlock,
  ProviderDirectoryBlock,
  TestimonialsBlock,
  FaqBlock,
  CtaBlock,
  RichTextBlock,
  MediaBlock,
]
