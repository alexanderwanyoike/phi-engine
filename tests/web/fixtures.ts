import { expect, test as base, type Page } from '@playwright/test';
import { hideRealGamepads } from './testGamepad';

export { expect };

/**
 * Fails each test that writes an error to the console of the page, or that throws in it. The pages
 * see only the fake gamepads of `testGamepad.ts`.
 */
export const test = base.extend<{ pageErrors: string[] }>({
  context: async ({ context }, use) => {
    await hideRealGamepads(context);
    await use(context);
  },
  baseURL: async ({ baseURL }, use) => {
    const url = baseURL ?? process.env.PHI_WEB_TEST_URL;
    if (!url) throw new Error('The browser test server did not give its URL.');
    await use(url);
  },
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('console', (message) => {
        if (message.type() === 'error') {
          errors.push(message.text());
        }
      });
      page.on('pageerror', (error) => errors.push(error.message));
      await use(errors);
      expect(errors).toEqual([]);
    },
    { auto: true },
  ],
});

/** The engine of the test page: Standard on WebGL2, Basic, or Full on WebGPU. */
export type TestBackend = 'standard' | 'basic' | 'full';

/**
 * Opens the test page, and waits until its module has loaded the engine of `backend`. The page
 * enables the test hooks for `hooks`.
 */
export const openTestPage = async (
  page: Page,
  {
    hooks = false,
    backend = 'standard',
    jumpBuffer = false,
    log,
  }: { hooks?: boolean; backend?: TestBackend; jumpBuffer?: boolean; log?: string } = {},
): Promise<void> => {
  const query = [
    backend !== 'standard' && `backend=${backend}`,
    hooks && 'hooks',
    jumpBuffer && 'jump-buffer',
    log !== undefined && `log=${log}`,
  ]
    .filter(Boolean)
    .join('&');
  await page.goto(query ? `/?${query}` : '/');
  await page.waitForFunction(() => window.phi !== undefined);
};
