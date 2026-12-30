/** Local test fixture: plans (app's seed) + marketing content. `payload run tests/site/seed-all.ts` */
import config from '@payload-config'
import { getPayload } from 'payload'
import { seedSite } from '../../src/collections/site/seed'
import { seedPlans } from '../../src/lib/plans-seed'

const payload = await getPayload({ config })
await seedPlans(payload)
console.log('site seed', JSON.stringify(await seedSite(payload)))
process.exit(0)
