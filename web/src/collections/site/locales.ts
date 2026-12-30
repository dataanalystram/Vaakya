/**
 * Site locales (marketing site only). English is live; the others are "ready": a page with that locale
 * is routed at /<code>/<slug> and linked through hreflang as soon as one is published.
 * Kept independent of Payload's `localization` option so the app's collections are untouched.
 */
export const SITE_LOCALES = [
  { code: 'en', label: 'English', hreflang: 'en', dir: 'ltr' },
  { code: 'hi', label: 'हिन्दी (Hindi)', hreflang: 'hi', dir: 'ltr' },
  { code: 'ta', label: 'தமிழ் (Tamil)', hreflang: 'ta', dir: 'ltr' },
  { code: 'te', label: 'తెలుగు (Telugu)', hreflang: 'te', dir: 'ltr' },
  { code: 'bn', label: 'বাংলা (Bengali)', hreflang: 'bn', dir: 'ltr' },
  { code: 'mr', label: 'मराठी (Marathi)', hreflang: 'mr', dir: 'ltr' },
  { code: 'gu', label: 'ગુજરાતી (Gujarati)', hreflang: 'gu', dir: 'ltr' },
  { code: 'kn', label: 'ಕನ್ನಡ (Kannada)', hreflang: 'kn', dir: 'ltr' },
  { code: 'ml', label: 'മലയാളം (Malayalam)', hreflang: 'ml', dir: 'ltr' },
  { code: 'pa', label: 'ਪੰਜਾਬੀ (Punjabi)', hreflang: 'pa', dir: 'ltr' },
  { code: 'or', label: 'ଓଡ଼ିଆ (Odia)', hreflang: 'or', dir: 'ltr' },
  { code: 'ur', label: 'اردو (Urdu)', hreflang: 'ur', dir: 'rtl' },
] as const

export type SiteLocale = (typeof SITE_LOCALES)[number]['code']
export const DEFAULT_LOCALE: SiteLocale = 'en'
export const NON_DEFAULT_LOCALES = SITE_LOCALES.filter((l) => l.code !== DEFAULT_LOCALE).map((l) => l.code) as string[]
export const isSiteLocale = (v: string): v is SiteLocale => SITE_LOCALES.some((l) => l.code === v)
export const localeDir = (code: string) => SITE_LOCALES.find((l) => l.code === code)?.dir ?? 'ltr'

/** Public path for a document: home → "/", locale prefix for non-English. */
export function sitePath(slug: string, locale: string = DEFAULT_LOCALE, base = ''): string {
  const clean = slug === 'home' ? '' : slug.replace(/^\/+|\/+$/g, '')
  const parts = [locale !== DEFAULT_LOCALE ? locale : '', base.replace(/^\/+|\/+$/g, ''), clean].filter(Boolean)
  return '/' + parts.join('/')
}
