import type { Page } from '@playwright/test';

/** All keys of `localStorage` with their values. */
export const storedValues = async (page: Page): Promise<Record<string, string>> =>
  page.evaluate(() => ({ ...localStorage }));

/** Fills `localStorage` until no more character has space. */
export const fillStorage = async (page: Page): Promise<void> =>
  page.evaluate(() => {
    let filler = '';
    for (let size = 4 * 1024 * 1024; size >= 1; size /= 2) {
      try {
        localStorage.setItem('filler', filler + 'x'.repeat(size));
        filler += 'x'.repeat(size);
      } catch {
        // This part has no space, so try a smaller one.
      }
    }
    if (filler.length < 1024 * 1024) throw new Error('The storage is not full.');
  });

/** Makes each later page a page where the browser blocks the storage. */
export async function blockStorage(page: Page): Promise<void> {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get: () => {
        throw new DOMException('Access is denied for this document.', 'SecurityError');
      },
    });
  });
}
