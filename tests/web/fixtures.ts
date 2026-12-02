import { expect, test as base, type Page } from '@playwright/test';

export { expect };

/** Fails each test that writes an error to the console of the page, or that throws in it. */
export const test = base.extend<{ pageErrors: string[] }>({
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

/** Opens the test page, and waits until its module has loaded the engine. */
export const openTestPage = async (page: Page): Promise<void> => {
  await page.goto('/');
  await page.waitForFunction(() => window.phi !== undefined);
};
