import type { Field, GlobalConfig } from 'payload'
import { adminOnly, anyone } from '../collections/site/access'
import { linkFields } from '../collections/site/fields/link'
import { revalidateGlobal } from '../collections/site/revalidate'

const access = { read: anyone, update: adminOnly }
const hooks = { afterChange: [revalidateGlobal] }
const navItem: Field[] = [...linkFields({ styles: false })]

export const Header: GlobalConfig = {
  slug: 'site-header',
  label: 'Header',
  admin: { group: 'Website' },
  access,
  hooks,
  versions: { drafts: true, max: 20 },
  fields: [
    { name: 'nav', type: 'array', maxRows: 8, fields: navItem },
    { name: 'signIn', type: 'group', fields: linkFields({ styles: false }).map((f) => ('required' in f ? { ...f, required: false } : f)) as Field[] },
    { name: 'cta', type: 'group', fields: linkFields({ styles: false }).map((f) => ('required' in f ? { ...f, required: false } : f)) as Field[] },
  ],
}

export const Footer: GlobalConfig = {
  slug: 'site-footer',
  label: 'Footer',
  admin: { group: 'Website' },
  access,
  hooks,
  versions: { drafts: true, max: 20 },
  fields: [
    { name: 'tagline', type: 'textarea' },
    { name: 'columns', type: 'array', maxRows: 5, fields: [{ name: 'title', type: 'text', required: true }, { name: 'links', type: 'array', fields: navItem }] },
    { name: 'legalLine', type: 'text', admin: { description: '{year} is replaced with the current year' } },
    { name: 'social', type: 'array', fields: [{ name: 'network', type: 'select', required: true, options: ['youtube', 'instagram', 'x', 'linkedin', 'github'] }, { name: 'url', type: 'text', required: true }] },
  ],
}

export const SiteSettings: GlobalConfig = {
  slug: 'site-settings',
  label: 'Site settings',
  admin: { group: 'Website' },
  access,
  hooks,
  fields: [
    { name: 'siteName', type: 'text', required: true, defaultValue: 'Vaakya' },
    { name: 'siteUrl', type: 'text', required: true, defaultValue: 'https://vaakya.pages.dev', admin: { description: 'Canonical origin, no trailing slash. NEXT_PUBLIC_SITE_URL overrides.' } },
    { name: 'appUrl', type: 'text', defaultValue: '', admin: { description: 'Origin of the web app if different (empty = same origin)' } },
    { name: 'signUpPath', type: 'text', defaultValue: '/sign-up' },
    { name: 'logo', type: 'upload', relationTo: 'site-media' },
    {
      name: 'organization',
      type: 'group',
      admin: { description: 'Used for Organization structured data' },
      fields: [
        { name: 'legalName', type: 'text' },
        { name: 'email', type: 'email' },
        { name: 'country', type: 'text', defaultValue: 'IN' },
        { name: 'sameAs', type: 'array', fields: [{ name: 'url', type: 'text', required: true }] },
      ],
    },
    {
      name: 'analytics',
      type: 'group',
      fields: [
        { name: 'cloudflareToken', type: 'text', admin: { description: 'Cloudflare Web Analytics beacon token (cookie-less). Empty = beacon off.' } },
        { name: 'firstParty', type: 'checkbox', defaultValue: true, admin: { description: 'Cookie-less first-party events (page views, CTA clicks, sign-up funnel)' } },
      ],
    },
    {
      name: 'cache',
      type: 'group',
      fields: [{ name: 'revalidateSeconds', type: 'number', defaultValue: 3600, min: 60, admin: { description: 'Fallback ISR window; publishing revalidates instantly.' } }],
    },
  ],
}

export const SeoDefaults: GlobalConfig = {
  slug: 'seo-defaults',
  label: 'SEO defaults',
  admin: { group: 'Website' },
  access,
  hooks,
  fields: [
    { name: 'titleTemplate', type: 'text', defaultValue: '%s · Vaakya', admin: { description: '%s = page title' } },
    { name: 'defaultTitle', type: 'text', required: true, defaultValue: 'Vaakya — captions for every Indian language' },
    { name: 'defaultDescription', type: 'textarea', required: true },
    { name: 'ogImage', type: 'upload', relationTo: 'site-media', admin: { description: '1200×630 default social card. Empty = generated card.' } },
    { name: 'twitterHandle', type: 'text' },
    { name: 'keywords', type: 'text' },
    { name: 'robots', type: 'group', fields: [{ name: 'allowIndexing', type: 'checkbox', defaultValue: true, admin: { description: 'Off = noindex everywhere + robots.txt Disallow: / (staging).' } }, { name: 'extraDisallow', type: 'array', fields: [{ name: 'path', type: 'text', required: true }] }] },
  ],
}

export const AnnouncementBar: GlobalConfig = {
  slug: 'announcement-bar',
  label: 'Announcement bar',
  admin: { group: 'Website' },
  access,
  hooks,
  versions: { drafts: true, max: 20 },
  fields: [
    { name: 'enabled', type: 'checkbox', defaultValue: false },
    { name: 'message', type: 'text' },
    { name: 'link', type: 'group', fields: linkFields({ styles: false }).map((f) => ('required' in f ? { ...f, required: false } : f)) as Field[] },
    { name: 'dismissible', type: 'checkbox', defaultValue: true },
    { name: 'campaignId', type: 'text', admin: { description: 'Change this to show the bar again to people who dismissed it' } },
    { name: 'endsAt', type: 'date' },
  ],
}

export const siteGlobals: GlobalConfig[] = [Header, Footer, SiteSettings, SeoDefaults, AnnouncementBar]
