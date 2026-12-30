import type { CollectionConfig } from 'payload'
import { isAdmin } from '../lib/access'

/**
 * Sellable plans. One minute allowance shared by captions and Auto Trim (no credits).
 * Prices are GST-inclusive, in minor units (paise / cents). App prices are higher than web because
 * app-store fees apply (reports/COST_AND_PRICING.md §3–4).
 */
export const Plans: CollectionConfig = {
  slug: 'plans',
  admin: { useAsTitle: 'name', defaultColumns: ['name', 'kind', 'priceInrPaise', 'minutes'], group: 'Billing' },
  access: { read: () => true, create: isAdmin, update: isAdmin, delete: isAdmin },
  fields: [
    { name: 'slug', type: 'text', required: true, unique: true, index: true },
    { name: 'name', type: 'text', required: true },
    { name: 'tagline', type: 'text' },
    { name: 'kind', type: 'select', required: true, options: ['free', 'pass', 'subscription', 'topup', 'addon'] },
    { name: 'priceInrPaise', type: 'number', required: true, min: 0, admin: { description: 'Web price (Razorpay), GST incl.' } },
    { name: 'priceAppInrPaise', type: 'number', min: 0, admin: { description: 'iOS/Android in-app price, GST incl.' } },
    { name: 'priceUsdCents', type: 'number', min: 0 },
    { name: 'priceYearlyInrPaise', type: 'number', min: 0, admin: { description: 'Yearly web price (subscriptions only)' } },
    { name: 'priceYearlyAppInrPaise', type: 'number', min: 0 },
    { name: 'storageGb', type: 'number', defaultValue: 1 },
    { name: 'retentionDays', type: 'number', defaultValue: 3 },
    { name: 'maxUploadGb', type: 'number', defaultValue: 2 },
    { name: 'cloudExportMinutes', type: 'number', defaultValue: 0, admin: { description: 'Cloud (server) export minutes per period, capped at 1080p30' } },
    { name: 'byokFairUseMinutes', type: 'number', defaultValue: 0 },
    { name: 'stackableMax', type: 'number', admin: { description: 'Add-ons: how many can be held at once' } },
    { name: 'mcpAccess', type: 'select', options: ['none', 'read', 'full'], defaultValue: 'full' },
    { name: 'exportFormats', type: 'json' },
    { name: 'periodDays', type: 'number', admin: { description: 'Validity; empty = never expires (top-ups)' } },
    { name: 'minutes', type: 'number', required: true, min: 0, admin: { description: 'Shared by captions and Auto Trim' } },
    { name: 'maxHeight', type: 'number', defaultValue: 1080 },
    { name: 'maxFps', type: 'number', defaultValue: 30 },
    { name: 'watermark', type: 'checkbox', defaultValue: false },
    { name: 'subtitleExport', type: 'checkbox', defaultValue: true },
    { name: 'customFonts', type: 'number', defaultValue: 0 },
    { name: 'devices', type: 'number', defaultValue: 2, admin: { description: 'Signed-in devices at once (soft limit)' } },
    { name: 'oncePerAccount', type: 'checkbox', defaultValue: false },
    { name: 'highlight', type: 'checkbox', defaultValue: false },
    { name: 'sort', type: 'number', defaultValue: 0 },
    { name: 'active', type: 'checkbox', defaultValue: true },
  ],
}
