import type { Field } from 'payload'

/** Per-document SEO. Empty values fall back to the SEO defaults global. */
export const seoField: Field = {
  name: 'meta',
  label: 'SEO',
  type: 'group',
  admin: { description: 'Leave empty to use the page title/excerpt and the site SEO defaults.' },
  fields: [
    { name: 'title', type: 'text', maxLength: 70, admin: { description: '≤ 60 characters recommended. Shown in search results and social cards.' } },
    { name: 'description', type: 'textarea', maxLength: 200, admin: { description: '120–160 characters recommended.' } },
    { name: 'image', type: 'upload', relationTo: 'site-media', admin: { description: 'Social card (1200×630). Falls back to the default OG image.' } },
    { name: 'canonical', type: 'text', admin: { description: 'Only if this content lives at another URL. Absolute or site-relative.' } },
    { name: 'noindex', type: 'checkbox', defaultValue: false, admin: { description: 'Hide from search engines and the sitemap.' } },
  ],
}
