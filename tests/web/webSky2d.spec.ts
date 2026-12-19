import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, test } from './fixtures';
import { captureCanvas, decodePng, sample } from './pngPixels';

const fixture = join(import.meta.dirname, 'fixtures/sky-2d');

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

/** Points left and right of the sky edge, and the sprite at the centre. */
const points = [
  [0.1, 0.15, 'blue'],
  [0.2, 0.85, 'blue'],
  [0.75, 0.15, 'green'],
  [0.9, 0.85, 'green'],
  [0.5, 0.5, 'red'],
] as const;

test('Standard WebGL2 draws the 2D sky of the desktop capture behind the sprite', async ({
  page,
}) => {
  await page.goto('/sky-2d-build/index.html?play&level=standard');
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
  for (const [u, v, colour] of points) {
    const expected = sample(desktop, u, v);
    const strongest = ['red', 'green', 'blue'][expected.indexOf(Math.max(...expected))];
    expect(strongest, `the desktop pixel is ${expected.join(',')}`).toBe(colour);
    const actual = sample(browser, u, v);
    actual.forEach((value, i) =>
      expect(
        Math.abs(value - expected[i]),
        `the 2D sky ${actual.join(',')} differs from ${expected.join(',')}`,
      ).toBeLessThanOrEqual(12),
    );
  }
});
