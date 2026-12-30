import { sqliteAdapter } from '@payloadcms/db-sqlite'
import { lexicalEditor } from '@payloadcms/richtext-lexical'
import path from 'path'
import { buildConfig, type Plugin } from 'payload'
import { fileURLToPath } from 'url'

import { Users } from './collections/Users'
import { Media } from './collections/Media'
import { Plans } from './collections/Plans'
import { Subscriptions } from './collections/Subscriptions'
import { UsageLedger } from './collections/UsageLedger'
import { Projects } from './collections/Projects'
import { Payments } from './collections/Payments'
import { Sessions } from './collections/Sessions'
import { LoginCodes } from './collections/LoginCodes'
import { UserProfiles } from './collections/UserProfiles'
import { AuthTokens } from './collections/AuthTokens'
import { RateLimits } from './collections/RateLimits'
import { Uploads } from './collections/Uploads'
import { ApiKeys } from './collections/ApiKeys'
import { AiKeys } from './collections/AiKeys'
import { siteCollections } from './collections/site' // marketing site (capt-site-seo)
import { siteGlobals } from './globals/site' // marketing site (capt-site-seo)
import { endpoints } from './lib/endpoints'
import { PRODUCT_NAME } from './lib/product'

const filename = fileURLToPath(import.meta.url)
const dirname = path.dirname(filename)

/**
 * Database
 *  - Cloudflare Workers (production): D1 through @payloadcms/db-d1-sqlite, binding `D1`
 *    (official Payload Workers template; see docs/DEPLOY_CLOUDFLARE.md). Selected when running inside
 *    workerd, or with PAYLOAD_DB=d1 (wrangler platform proxy, e.g. `payload migrate` against D1).
 *  - Local dev / tests: SQLite file (DATABASE_URL=file:...) — same SQL dialect as D1.
 *  - Postgres stays available (DATABASE_URL=postgres://…) for self-hosting off Cloudflare.
 * Storage: R2 binding `R2` when present (uploads + renders); local disk otherwise.
 */
const isWorkerd = typeof navigator !== 'undefined' && navigator.userAgent === 'Cloudflare-Workers'
const useD1 = isWorkerd || process.env.PAYLOAD_DB === 'd1'

type CfEnv = { D1?: unknown; R2?: unknown }
async function cloudflareEnv(): Promise<CfEnv> {
  if (isWorkerd) {
    const { getCloudflareContext } = await import('@opennextjs/cloudflare')
    return (await getCloudflareContext({ async: true })).env as CfEnv
  }
  const wrangler = await import(/* webpackIgnore: true */ `${'__wrangler'.replaceAll('_', '')}`)
  const proxy = await wrangler.getPlatformProxy({ environment: process.env.CLOUDFLARE_ENV, remoteBindings: process.env.PAYLOAD_CLOUDFLARE_REMOTE === 'true' })
  return proxy.env as CfEnv
}

const cf: CfEnv = useD1 ? await cloudflareEnv() : {}
const dbUrl = process.env.DATABASE_URL || 'file:./vaakya-dev.db'

async function database() {
  if (useD1) {
    const { sqliteD1Adapter } = await import('@payloadcms/db-d1-sqlite')
    return sqliteD1Adapter({ binding: cf.D1 as never })
  }
  if (dbUrl.startsWith('postgres')) {
    const { postgresAdapter } = await import('@payloadcms/db-postgres')
    return postgresAdapter({ pool: { connectionString: dbUrl } })
  }
  return sqliteAdapter({ client: { url: dbUrl } })
}

const plugins: Plugin[] = []
if (cf.R2) {
  const { r2Storage } = await import('@payloadcms/storage-r2')
  plugins.push(r2Storage({ bucket: cf.R2 as never, collections: { media: true, 'site-media': true } }))
}

export default buildConfig({
  admin: {
    user: Users.slug,
    meta: { titleSuffix: ` · ${PRODUCT_NAME}` },
    importMap: { baseDir: path.resolve(dirname) },
    components: {
      // Payload's own password form is disabled (custom auth): send admins to the real sign-in page.
      afterLogin: ['/components/admin/AdminSignIn#AdminSignIn'],
      views: { analytics: { Component: '/components/admin/AnalyticsView#AnalyticsView', path: '/analytics' }, siteAnalytics: { Component: '/components/site/admin/SiteAnalyticsView#SiteAnalyticsView', path: '/site-analytics' } },
      afterNavLinks: ['/components/admin/AnalyticsLink#AnalyticsLink', '/components/site/admin/SiteAnalyticsLink#SiteAnalyticsLink'],
    },
  },
  collections: [Users, Plans, Subscriptions, UsageLedger, Projects, Media, Uploads, Payments, Sessions, LoginCodes, AuthTokens, RateLimits, UserProfiles, ApiKeys, AiKeys, ...siteCollections],
  globals: [...siteGlobals],
  endpoints,
  editor: lexicalEditor(),
  secret: process.env.PAYLOAD_SECRET || '',
  typescript: { outputFile: path.resolve(dirname, 'payload-types.ts') },
  db: await database(),
  // sharp is a native module (not available on Workers); we never resize images server-side.
  plugins,
  telemetry: false,
})
