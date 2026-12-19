import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';
import { captureCanvas, decodePng, sample } from './pngPixels';
import { permitFullProbe, swiftShaderLaunchOptions } from './swiftShaderWebGpu';

const fixture = join(import.meta.dirname, 'fixtures/shaders');

test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
test.use({
  viewport: { width: 640, height: 360 },
  deviceScaleFactor: 1,
  launchOptions: swiftShaderLaunchOptions,
});

/** Points in the right half, where the screen effect of the fixture keeps the sky. */
const skyPoints = [
  [0.75, 0.1],
  [0.95, 0.5],
  [0.85, 0.9],
];

/** Whether the game canvas has a context of the kind. */
const hasContext = (page: Page, kind: string): Promise<boolean> =>
  page.locator('canvas').evaluate((canvas: HTMLCanvasElement, contextKind) => {
    const getContext = Reflect.get(canvas, 'getContext') as (
      this: HTMLCanvasElement,
      kind: string,
    ) => unknown;
    return getContext.call(canvas, contextKind) !== null;
  }, kind);

/** Compares the sky of the canvas with the desktop capture of the same level. */
const expectDesktopSky = async (page: Page, reference: string, level: string): Promise<void> => {
  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  // WebGL validation can report an error after the first frame.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
  await expect(page.locator('#error')).toBeHidden();
  const image = await captureCanvas(page);
  await test.info().attach(level, { body: image, contentType: 'image/png' });
  const browser = await decodePng(page, image);
  const desktop = await decodePng(page, await readFile(join(fixture, reference)));
  expect([browser.width, browser.height]).toEqual([desktop.width, desktop.height]);
  for (const [u, v] of skyPoints) {
    const expected = sample(desktop, u, v);
    const [red, green, blue] = expected;
    // The test sky is green, and the gradient sky has no green pixel.
    expect(green, `the desktop sky is ${expected.join(',')}`).toBeGreaterThan(
      Math.max(red, blue) + 60,
    );
    const actual = sample(browser, u, v);
    actual.forEach((value, i) =>
      expect(
        Math.abs(value - expected[i]),
        `${level} sky ${actual.join(',')} differs from ${expected.join(',')}`,
      ).toBeLessThanOrEqual(12),
    );
  }
};

test('Standard WebGL2 draws the game sky of the desktop capture', async ({ page }) => {
  await page.goto('/shader-build/index.html?play&level=standard');
  await expectDesktopSky(page, 'reference-2.png', 'Standard');
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('Full WebGPU draws the game sky of the desktop capture', async ({ page }) => {
  await page.goto('/shader-build/index.html?level=full');
  await permitFullProbe(page);
  await page.getByRole('button', { name: 'Play' }).click();
  await expectDesktopSky(page, 'reference-full-2.png', 'Full');
  expect(await hasContext(page, 'webgpu')).toBe(true);
});
