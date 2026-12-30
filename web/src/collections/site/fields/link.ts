import type { Field } from 'payload'

/** A button/link. `trackAs` becomes the CTA label in first-party analytics. */
export const linkFields = (opts: { styles?: boolean } = {}): Field[] => [
  { name: 'label', type: 'text', required: true },
  {
    name: 'href',
    type: 'text',
    required: true,
    admin: { description: 'Site path (/pricing), app path (/sign-up) or full URL.' },
    validate: (v: unknown) => !v || (typeof v === 'string' && /^(\/|https?:\/\/|mailto:|#)/.test(v)) || 'Start with /, #, https:// or mailto:',
  },
  ...(opts.styles === false
    ? []
    : ([{ name: 'style', type: 'select', defaultValue: 'primary', options: ['primary', 'secondary', 'quiet'] }] as Field[])),
  { name: 'trackAs', type: 'text', admin: { description: 'Analytics label for clicks (e.g. hero_start_free). Empty = not tracked.' } },
  { name: 'newTab', type: 'checkbox', defaultValue: false },
]

export const linkGroup = (name: string, label?: string, required = false): Field => ({
  name,
  label,
  type: 'group',
  fields: linkFields().map((f) => (!required && 'required' in f ? { ...f, required: false } : f)) as Field[],
})
