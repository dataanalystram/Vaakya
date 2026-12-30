import type { CollectionConfig } from 'payload'
import { selfOrAdmin } from '../lib/access'

export const Media: CollectionConfig = {
  slug: 'media',
  access: {
    read: selfOrAdmin('owner'),
    create: ({ req }) => Boolean(req.user),
    update: selfOrAdmin('owner'),
    delete: selfOrAdmin('owner'),
  },
  hooks: {
    beforeChange: [
      ({ req, data, operation }) => {
        if (operation === 'create' && req.user && !data.owner) data.owner = req.user.id
        return data
      },
    ],
  },
  fields: [
    { name: 'alt', type: 'text' },
    { name: 'owner', type: 'relationship', relationTo: 'users' },
  ],
  upload: {
    staticDir: process.env.MEDIA_DIR || 'media',
    mimeTypes: ['video/*', 'audio/*'],
  },
}
