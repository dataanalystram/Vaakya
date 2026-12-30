import { withPayload } from '@payloadcms/next/withPayload'
import type { NextConfig } from 'next'
import path from 'path'
import { fileURLToPath } from 'url'

const __filename = fileURLToPath(import.meta.url)
const dirname = path.dirname(__filename)

const nextConfig: NextConfig = {
  devIndicators: false,
  images: {
    localPatterns: [
      {
        pathname: '/api/media/file/**',
      },
    ],
  },
  webpack: (webpackConfig) => {
    webpackConfig.resolve.extensionAlias = {
      '.cjs': ['.cts', '.cjs'],
      '.js': ['.ts', '.tsx', '.js', '.jsx'],
      '.mjs': ['.mts', '.mjs'],
    }

    return webpackConfig
  },
  turbopack: {
    root: path.resolve(dirname),
  },
}

const payloadNextConfig = withPayload(nextConfig, { devBundleServerPackages: false })

// capt-site-seo: Payload adds Accept-CH/Vary/Critical-CH (Sec-CH-Prefers-Color-Scheme) to every route ('/:path*').
// Critical-CH makes Chromium restart the first request of every public page (~630 ms measured in Lighthouse r1).
// Only the admin UI reads that hint, so the rule carrying Critical-CH is limited to /admin. Other rules untouched.
export default {
  ...payloadNextConfig,
  headers: async () => {
    const rules = (await payloadNextConfig.headers?.()) ?? []
    return rules.map((rule) =>
      rule.headers.some((h) => h.key.toLowerCase() === 'critical-ch')
        ? { ...rule, source: '/admin/:path*' }
        : rule,
    )
  },
} satisfies NextConfig
