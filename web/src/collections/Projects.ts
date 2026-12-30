import type { CollectionConfig } from 'payload'
import { selfOrAdmin, writable } from '../lib/access'

export const Projects: CollectionConfig = {
  slug: 'projects',
  admin: { useAsTitle: 'title', defaultColumns: ['title', 'owner', 'status', 'language'] },
  access: {
    read: selfOrAdmin('owner'),
    update: (a) => (writable(a.req) ? selfOrAdmin('owner')(a) : false),
    delete: (a) => (writable(a.req) ? selfOrAdmin('owner')(a) : false),
    create: ({ req }) => Boolean(req.user) && writable(req),
  },
  hooks: {
    beforeChange: [
      ({ req, data, operation }) => {
        if (operation === 'create' && req.user && req.user.role !== 'admin') data.owner = req.user.id
        return data
      },
    ],
  },
  fields: [
    { name: 'title', type: 'text', required: true },
    { name: 'owner', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'media', type: 'upload', relationTo: 'media' },
    { name: 'upload', type: 'relationship', relationTo: 'uploads', admin: { description: 'Cloud copy of the video (resumable upload)' } },
    { name: 'audioUpload', type: 'relationship', relationTo: 'uploads', admin: { description: '16 kHz mono audio extracted on the device — all captioning needs' } },
    { name: 'language', type: 'text', admin: { description: 'ISO 639-1, empty = auto-detect' } },
    { name: 'script', type: 'select', options: ['native', 'roman', 'both'], defaultValue: 'native' },
    { name: 'autoTrim', type: 'checkbox', defaultValue: false },
    { name: 'useOwnKey', type: 'checkbox', defaultValue: false, admin: { description: 'Transcribe with the user’s own AI key (BYOK) instead of Vaakya minutes' } },
    { name: 'asrProvider', type: 'text', admin: { readOnly: true, description: 'Which ASR ran the last job' } },
    { name: 'aspect', type: 'select', options: ['9:16', 'original', '1:1', '4:5', '16:9'], defaultValue: '9:16' },
    { name: 'background', type: 'text', defaultValue: '#14161a' },
    { name: 'stylePreset', type: 'text', admin: { description: 'Caption style id (engine preset)' } },
    { name: 'styleOverrides', type: 'json' },
    { name: 'font', type: 'text' },
    { name: 'timeline', type: 'json', admin: { description: 'Multi-track edit (video/audio/music/text/caption lanes)' } },
    { name: 'words', type: 'json', admin: { description: 'Edited word list (text/start/end) used for captions' } },
    { name: 'renders', type: 'json', admin: { description: 'Engine render jobs [{id,status,settings,createdAt}]' } },
    { name: 'durationSec', type: 'number' },
    {
      name: 'status',
      type: 'select',
      options: ['draft', 'queued', 'processing', 'done', 'failed'],
      defaultValue: 'draft',
    },
    { name: 'engineJobId', type: 'text', admin: { readOnly: true } },
    { name: 'engineMediaPath', type: 'text', admin: { readOnly: true } },
    { name: 'transcript', type: 'json', admin: { readOnly: true } },
    { name: 'captions', type: 'json' },
    { name: 'trimPlan', type: 'json' },
    { name: 'srt', type: 'textarea' },
    { name: 'error', type: 'text', admin: { readOnly: true } },
  ],
}
