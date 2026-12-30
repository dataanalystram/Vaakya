import type { CollectionConfig } from 'payload'
import { adminOnly, anyone } from './access'

/** Images for the marketing site. Public read; alt text is mandatory (accessibility + SEO). */
export const SiteMedia: CollectionConfig = {
  slug: 'site-media',
  labels: { singular: 'Site image', plural: 'Site images' },
  admin: { group: 'Website', useAsTitle: 'alt', description: 'Images used on the public website. Stored in R2 when the R2 binding is present.' },
  access: { read: anyone, create: adminOnly, update: adminOnly, delete: adminOnly },
  fields: [
    { name: 'alt', type: 'text', required: true, admin: { description: 'Describe the image for screen readers and search (required).' } },
    { name: 'caption', type: 'text' },
    { name: 'credit', type: 'text', admin: { description: 'Licence / source credit' } },
  ],
  upload: {
    staticDir: process.env.SITE_MEDIA_DIR || 'site-media',
    mimeTypes: ['image/png', 'image/jpeg', 'image/webp', 'image/avif'],
    // No server-side resizing (sharp is unavailable on Workers); responsive sizes come from the image loader.
  },
}
