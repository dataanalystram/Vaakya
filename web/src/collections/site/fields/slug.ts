import type { Field, FieldHook } from 'payload'

export const slugify = (v: string) =>
  v
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .trim()
    .replace(/[^a-z0-9/]+/g, '-')
    .replace(/\/{2,}/g, '/')
    .replace(/(^[-/]+|[-/]+$)/g, '')

const format =
  (fallback: string): FieldHook =>
  ({ value, data }) => {
    if (typeof value === 'string' && value.trim()) return slugify(value)
    const src = data?.[fallback]
    return typeof src === 'string' ? slugify(src) : value
  }

/** Clean, lowercase, hyphenated slug. `allowNested` keeps "/" (e.g. features/auto-trim). */
export function slugField(from = 'title', opts: { unique?: boolean; allowNested?: boolean } = {}): Field {
  return {
    name: 'slug',
    type: 'text',
    index: true,
    unique: opts.unique ?? false,
    required: true,
    admin: { position: 'sidebar', description: opts.allowNested ? 'URL path. Lowercase, hyphens; "/" allowed for nesting. "home" = site root.' : 'URL segment. Lowercase letters, digits and hyphens.' },
    hooks: { beforeValidate: [format(from)] },
    validate: (v: unknown) => {
      if (typeof v !== 'string' || !v) return 'Slug is required'
      const re = opts.allowNested ? /^[a-z0-9]+(?:[-/][a-z0-9]+)*$/ : /^[a-z0-9]+(?:-[a-z0-9]+)*$/
      return re.test(v) || 'Use lowercase letters, digits and single hyphens'
    },
  }
}
