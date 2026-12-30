import { defineConfig, devices } from '@playwright/test'

/**
 * Marketing-site e2e. Expects a running server at SITE_URL (default http://localhost:3100) with seeded content
 * (tests/site/seed-all.ts). A real-browser UA is used because the analytics endpoint drops headless/bot UAs.
 */
const UA_DESKTOP = 'Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36 VaakyaE2E'
const UA_MOBILE = 'Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Mobile Safari/537.36 VaakyaE2E'
export default defineConfig({
  testDir: './e2e',
  timeout: 180_000,
  expect: { timeout: 15_000 },
  workers: 1,
  retries: 0,
  reporter: [['list'], ['json', { outputFile: process.env.SITE_E2E_JSON || 'test-results/site-e2e.json' }]],
  use: { baseURL: process.env.SITE_URL || 'http://localhost:3100', trace: 'off', screenshot: 'only-on-failure' },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 }, userAgent: UA_DESKTOP } },
    { name: 'mobile', use: { ...devices['Pixel 7'], userAgent: UA_MOBILE } },
  ],
})
