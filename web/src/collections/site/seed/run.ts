/** `pnpm payload run src/collections/site/seed/run.ts` — seeds/refreshes marketing-site content (idempotent). */
import config from '@payload-config'
import { getPayload } from 'payload'
import { seedSite } from './index'

const payload = await getPayload({ config })
const counts = await seedSite(payload)
console.log('site seed done', JSON.stringify(counts))
process.exit(0)
