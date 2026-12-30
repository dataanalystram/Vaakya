import type { CollectionConfig } from 'payload'
import { isAdmin, selfOrAdmin } from '../lib/access'

/**
 * Resumable multipart uploads (multi-GB). One row per file; parts are recorded as they arrive so an
 * interrupted upload resumes from the first missing part. Backend: local disk in dev (shared with
 * the engine's media root), R2 multipart (S3-compatible) in production.
 */
export const Uploads: CollectionConfig = {
  slug: 'uploads',
  admin: { defaultColumns: ['filename', 'user', 'size', 'status', 'createdAt'], group: 'Content' },
  access: { read: selfOrAdmin('user'), create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'user', type: 'relationship', relationTo: 'users', required: true, index: true },
    { name: 'filename', type: 'text', required: true },
    { name: 'mime', type: 'text' },
    { name: 'size', type: 'number', required: true, min: 1 },
    { name: 'partSize', type: 'number', required: true },
    { name: 'totalParts', type: 'number', required: true },
    { name: 'parts', type: 'json', admin: { description: '[{n,size,etag}]' } },
    { name: 'backend', type: 'select', options: ['local', 'r2'], defaultValue: 'local' },
    { name: 'objectKey', type: 'text' },
    { name: 'r2UploadId', type: 'text' },
    { name: 'status', type: 'select', options: ['uploading', 'complete', 'aborted', 'rejected'], defaultValue: 'uploading', index: true },
    { name: 'enginePath', type: 'text', admin: { description: 'Path under the engine media root' } },
    { name: 'probe', type: 'json', admin: { description: 'Engine media probe (codec, fps, rotation, HDR, warnings)' } },
    { name: 'error', type: 'text' },
    { name: 'expiresAt', type: 'date', admin: { description: 'Deleted after the plan retention period' } },
  ],
}
