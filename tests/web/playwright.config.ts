import { defineConfig, devices } from '@playwright/test';
import { PORT } from './serve';

export default defineConfig({
  testDir: '.',
  outputDir: 'test-results',
  globalSetup: './serve.ts',
  forbidOnly: Boolean(process.env.CI),
  reporter: 'list',
  // Each software renderer uses the CPU cores of the hosted runner.
  workers: process.env.CI ? 1 : undefined,
  timeout: 60_000,
  use: {
    ...devices['Desktop Chrome'],
    baseURL: `http://127.0.0.1:${PORT}/`,
  },
});
