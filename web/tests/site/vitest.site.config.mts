import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'
import tsconfigPaths from 'vite-tsconfig-paths'

/** Marketing-site integration tests (Payload local API + SQLite). Run: npx vitest run --config tests/site/vitest.site.config.mts */
export default defineConfig({
  plugins: [tsconfigPaths(), react()],
  test: {
    environment: 'node',
    include: ['tests/site/**/*.int.spec.ts'],
    testTimeout: 120_000,
    hookTimeout: 1_200_000, // first import of payload + config from JuiceFS can take minutes
    fileParallelism: false,
  },
})
