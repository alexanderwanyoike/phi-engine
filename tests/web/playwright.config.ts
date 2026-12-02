import { defineConfig, devices } from '@playwright/test';
import { PORT } from './serve';

export default defineConfig({
  testDir: '.',
  outputDir: 'test-results',
  globalSetup: './serve.ts',
  forbidOnly: Boolean(process.env.CI),
  reporter: 'list',
  timeout: 60_000,
  use: {
    ...devices['Desktop Chrome'],
    baseURL: `http://127.0.0.1:${PORT}/`,
    viewport: { width: 1280, height: 800 },
  },
});
