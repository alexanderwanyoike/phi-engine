import { defineConfig, devices } from '@playwright/test';

const PORT = 4420;

/** The tests open the built site, so run `yarn build:game` and `yarn build` first. */
export default defineConfig({
  testDir: 'tests',
  outputDir: 'test-results',
  forbidOnly: Boolean(process.env.CI),
  reporter: 'list',
  timeout: 60_000,
  use: {
    ...devices['Desktop Chrome'],
    baseURL: `http://localhost:${PORT}/phi-engine/`,
  },
  webServer: {
    command: `yarn preview --port ${PORT}`,
    url: `http://localhost:${PORT}/phi-engine/`,
    reuseExistingServer: false,
  },
});
