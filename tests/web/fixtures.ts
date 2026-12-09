import { expect, test as base, type Page } from '@playwright/test';

export { expect };

/** Fails each test that writes an error to the console of the page, or that throws in it. */
export const test = base.extend<{ pageErrors: string[] }>({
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

/**
 * Opens the test page, and waits until its module has loaded the engine. The page loads the
 * Basic engine for `basic` and enables the test hooks for `hooks`.
 */
export const openTestPage = async (
  page: Page,
  { hooks = false, basic = false } = {},
): Promise<void> => {
  let path = '/';
  if (basic) path = '/?basic';
  if (hooks) path = basic ? '/?basic&hooks' : '/?hooks';
  await page.goto(path);
  await page.waitForFunction(() => window.phi !== undefined);
};
