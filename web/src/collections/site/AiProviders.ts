import type { CollectionConfig } from 'payload'
import { adminOnly, publishedOrAdmin } from './access'
import { seoField } from './fields/seo'
import { slugField } from './fields/slug'
import { revalidateCollection } from './revalidate'
import { previewUrl } from './preview'

const rv = revalidateCollection((d) => ['/use-your-own-ai', `/use-your-own-ai/${d.slug}`])

/**
 * R14 "Bring your own key / use it free": one entry per AI provider or local runtime.
 * Facts (free tier, limits, prices) must come from research/BYOK_PROVIDERS.md or the provider's own page,
 * with `factsSource` + `factsCheckedOn` filled. Never invent prices.
 */
export const AiProviders: CollectionConfig = {
  slug: 'ai-providers',
  labels: { singular: 'AI provider', plural: 'AI providers (BYOK)' },
  admin: {
    group: 'Website',
    useAsTitle: 'name',
    defaultColumns: ['name', 'kind', 'usedFor', 'factsCheckedOn', '_status'],
    livePreview: { url: ({ data }) => previewUrl(`/use-your-own-ai/${data?.slug ?? ''}`) },
  },
  access: { read: publishedOrAdmin, create: adminOnly, update: adminOnly, delete: adminOnly, readVersions: adminOnly },
  versions: { drafts: true, maxPerDoc: 20 },
  defaultSort: 'sort',
  hooks: { afterChange: [rv.afterChange], afterDelete: [rv.afterDelete] },
  fields: [
    { name: 'name', type: 'text', required: true },
    slugField('name', { unique: true }),
    { name: 'kind', type: 'select', required: true, options: [{ label: 'Cloud API key', value: 'cloud' }, { label: 'Runs on your computer', value: 'local' }] },
    { name: 'usedFor', type: 'select', hasMany: true, options: [{ label: 'Speech to text (captions)', value: 'asr' }, { label: 'Text polish / translation', value: 'llm' }] },
    { name: 'tagline', type: 'text', required: true, admin: { description: 'One plain sentence: what it gives you' } },
    { name: 'freeTier', type: 'textarea', admin: { description: 'What is free, in plain words — from the research file / provider page only' } },
    { name: 'goodFor', type: 'textarea' },
    { name: 'watchOut', type: 'textarea', admin: { description: 'Limits, privacy notes, card required, etc.' } },
    { name: 'getKeyUrl', type: 'text', admin: { description: 'Where to create the key / download the app' } },
    { name: 'steps', type: 'array', minRows: 1, maxRows: 6, admin: { description: '3–4 short steps a non-technical person can follow' }, fields: [{ name: 'text', type: 'text', required: true }] },
    { name: 'factsSource', type: 'text', admin: { description: 'URL or research/BYOK_PROVIDERS.md section' } },
    { name: 'factsCheckedOn', type: 'date' },
    { name: 'needsReview', type: 'checkbox', defaultValue: false, admin: { description: 'Facts not yet confirmed against research/BYOK_PROVIDERS.md' } },
    { name: 'sort', type: 'number', defaultValue: 0 },
    seoField,
  ],
}
