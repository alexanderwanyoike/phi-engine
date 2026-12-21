import { copyFile } from 'node:fs/promises';
import { join } from 'node:path';
import { captureWithDesktop, hasContext } from './desktopCapture';
import { expect, test } from './fixtures';
import type { Pixels } from './pngPixels';

const fixture = join(import.meta.dirname, 'fixtures/fonts');
const build = '/fonts-build/index.html';

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

/** The share of pixels with a channel that differs by more than 48 between the two pictures. */
const differentShare = (browser: Pixels, desktop: Pixels): number => {
  let different = 0;
  for (let i = 0; i < browser.data.length; i += 4) {
    if ([0, 1, 2].some((c) => Math.abs(browser.data[i + c] - desktop.data[i + c]) > 48)) {
      different += 1;
    }
  }
  return different / (browser.data.length / 4);
};

/** The share of pixels that are brighter than the dark background, so text is there. */
const inkShare = ({ data }: Pixels): number => {
  let ink = 0;
  for (let i = 0; i < data.length; i += 4) {
    if (data[i] + data[i + 1] + data[i + 2] > 300) ink += 1;
  }
  return ink / (data.length / 4);
};

test('Standard WebGL2 draws the project fonts as the desktop does', async ({ page }) => {
  await page.goto(`${build}?play&level=standard`);
  const reference = join(fixture, 'reference-2.png');
  await copyFile(reference, test.info().outputPath('Standard-desktop.png'));
  const { browser, desktop } = await captureWithDesktop(page, reference, 'Standard');
  // Three lines of text, so a picture with no text does not match by chance.
  expect(inkShare(desktop)).toBeGreaterThan(0.01);
  expect(differentShare(browser, desktop)).toBeLessThan(0.005);
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('a font file that the host does not give stops the game with missing-file', async ({
  page,
  pageErrors,
}) => {
  // The second font of phi.toml, so the error names the file that the host did not give.
  await page.route('**/fonts-build/game/fonts/CapFromH-Regular.ttf', (route) =>
    route.fulfill({ status: 404 }),
  );
  await page.goto(`${build}?play&level=standard`);
  await expect(page.locator('#error')).toBeVisible({ timeout: 30_000 });
  await expect(page.locator('#error-title')).toHaveText('A game file is missing');
  await expect(page.locator('#error-message')).toContainText('fonts/CapFromH-Regular.ttf');
  // The browser writes each failed download to the console.
  expect(pageErrors).toEqual([expect.stringContaining('404')]);
  pageErrors.splice(0);
});
