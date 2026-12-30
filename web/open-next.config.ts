/**
 * OpenNext for Cloudflare config (used by `opennextjs-cloudflare build|preview|deploy`).
 * Wrangler config: deploy/wrangler.toml, copied to web/wrangler.toml before building.
 *
 * STATUS: written 2026-12-27, not yet built or deployed (see docs/DEPLOY_CLOUDFLARE.md).
 * The @opennextjs/cloudflare package was not present in web/node_modules when this was written,
 * so the import paths follow the package's documented v1 API and are unverified here.
 *
 * ISR cache: none for now (pages re-render per isolate). Once R2 is enabled, create the
 * `vaakya-next-cache` bucket, uncomment the NEXT_INC_CACHE_R2_BUCKET binding in wrangler.toml and
 * the two r2IncrementalCache lines below.
 */
import { defineCloudflareConfig } from '@opennextjs/cloudflare'
// import r2IncrementalCache from '@opennextjs/cloudflare/overrides/incremental-cache/r2-incremental-cache'

export default defineCloudflareConfig({
  // incrementalCache: r2IncrementalCache,
})
