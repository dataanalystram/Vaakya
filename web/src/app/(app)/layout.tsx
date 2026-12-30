import React from 'react'
import type { Metadata, Viewport } from 'next'
import './app.css'
import { Providers } from './_ui/kit'

export const metadata: Metadata = {
  title: { default: 'Vaakya', template: '%s · Vaakya' },
  description: 'Captions in every Indian language, Auto Trim and a simple editor.',
  robots: { index: false },
}
export const viewport: Viewport = { width: 'device-width', initialScale: 1, themeColor: '#0d0b10' }

export default function AppLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>
        <Providers>{children}</Providers>
      </body>
    </html>
  )
}
