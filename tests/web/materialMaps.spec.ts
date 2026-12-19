import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, test } from './fixtures';
import { captureCanvas, decodePng, sample } from './pngPixels';

const fixture = join(import.meta.dirname, 'fixtures/material-maps');

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

/** Two points on the plane with the metal, rough and occlusion maps, then one on the plain plane. */
const mapped = [
  [0.4, 0.65],
  [0.25, 0.68],
] as const;
const plain = [0.72, 0.65] as const;

const difference = (a: number[], b: number[]): number =>
  a.reduce((sum, value, i) => sum + Math.abs(value - b[i]), 0);

test('Standard WebGL2 draws the metal, rough and occlusion maps of the desktop capture', async ({
  page,
}) => {
  await page.goto('/material-maps-build/index.html?play&level=standard');
  await expect(page.locator('canvas')).toBeFocused({ timeout: 30_000 });
  // WebGL validation can report an error after the first frame.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
  await expect(page.locator('#error')).toBeHidden();
  const image = await captureCanvas(page);
  await test.info().attach('Standard', { body: image, contentType: 'image/png' });
  const browser = await decodePng(page, image);
  const desktop = await decodePng(page, await readFile(join(fixture, 'reference-2.png')));
  expect([browser.width, browser.height]).toEqual([desktop.width, desktop.height]);
  const plainColour = sample(desktop, ...plain);
  for (const [u, v] of [...mapped, plain]) {
    const expected = sample(desktop, u, v);
    const actual = sample(browser, u, v);
    actual.forEach((value, i) =>
      expect(
        Math.abs(value - expected[i]),
        `the plane ${actual.join(',')} differs from ${expected.join(',')}`,
      ).toBeLessThanOrEqual(12),
    );
  }
  for (const [u, v] of mapped) {
    // The maps make a smooth metal with a bright reflection, so a browser that drops the maps
    // draws the colour of the plain plane and misses the desktop colour.
    expect(difference(sample(desktop, u, v), plainColour)).toBeGreaterThan(60);
  }
});
