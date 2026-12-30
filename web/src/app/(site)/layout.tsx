import type { Metadata, Viewport } from 'next'
import { draftMode } from 'next/headers'
import Script from 'next/script'
import type { ReactNode } from 'react'
import { Analytics } from '@/components/site/Analytics'
import { Announcement } from '@/components/site/Announcement'
import { Footer } from '@/components/site/Footer'
import { Header } from '@/components/site/Header'
import { JsonLd } from '@/components/site/JsonLd'
import { LivePreviewListener } from '@/components/site/LivePreviewListener'
import { getSiteChrome } from '@/components/site/lib/data'
import { organization, website } from '@/components/site/lib/jsonld'
import { siteOrigin } from '@/components/site/lib/url'
import './site.css'

export async function generateMetadata(): Promise<Metadata> {
  const { settings, seo } = await getSiteChrome()
  const origin = siteOrigin(settings)
  return {
    metadataBase: new URL(origin),
    title: { default: seo.defaultTitle || 'Vaakya', template: seo.titleTemplate || '%s · Vaakya' },
    description: seo.defaultDescription || undefined,
    applicationName: settings.siteName || 'Vaakya',
    icons: { icon: [{ url: '/site/favicon.svg', type: 'image/svg+xml' }], apple: '/site/apple-touch-icon.png' },
    manifest: '/site/site.webmanifest',
    formatDetection: { telephone: false },
  }
}

export const viewport: Viewport = { themeColor: '#f3eee4', width: 'device-width', initialScale: 1 }

export default async function SiteLayout({ children }: { children: ReactNode }) {
  const { settings, header, footer, announcement } = await getSiteChrome()
  const preview = (await draftMode()).isEnabled
  const cfToken: string | undefined = settings?.analytics?.cloudflareToken || undefined
  const serverURL = process.env.NEXT_PUBLIC_SERVER_URL || siteOrigin(settings)
  return (
    <html lang="en-IN">
      <head>
        <link rel="preload" href="/site/fonts/bricolage-latin.woff2" as="font" type="font/woff2" crossOrigin="" />
        <link rel="preload" href="/site/fonts/figtree-latin.woff2" as="font" type="font/woff2" crossOrigin="" />
      </head>
      <body className="site">
        <a href="#main" className="skip">
          Skip to content
        </a>
        <Announcement data={announcement} />
        <Header header={header} settings={settings} />
        <main id="main" tabIndex={-1}>
          {children}
        </main>
        <Footer footer={footer} settings={settings} />
        <JsonLd data={[organization(settings), website(settings)]} />
        <Analytics enabled={!preview && settings?.analytics?.firstParty !== false} />
        {cfToken && !preview ? (
          <Script src="https://static.cloudflareinsights.com/beacon.min.js" strategy="lazyOnload" data-cf-beacon={JSON.stringify({ token: cfToken })} />
        ) : null}
        {preview ? <LivePreviewListener serverURL={serverURL} /> : null}
      </body>
    </html>
  )
}
