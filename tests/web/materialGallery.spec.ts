import { join } from 'node:path';
import type { Page } from '@playwright/test';
import {
  captureWithDesktop,
  expectDesktopPoints,
  hasContext,
  playFull,
  type Point,
} from './desktopCapture';
import { expect, test } from './fixtures';
import { captureCanvas, decodePng, sample } from './pngPixels';
import { swiftShaderLaunchOptions } from './swiftShaderWebGpu';

const example = join(import.meta.dirname, '../../examples/material_gallery');

test.use({
  viewport: { width: 640, height: 360 },
  deviceScaleFactor: 1,
  launchOptions: swiftShaderLaunchOptions,
});

/**
 * The rift crystal in the render texture of the unlit disk, the sky inside the disk, the Meshy
 * model, a metal floor tile and a rough floor tile.
 */
const points: Point[] = [
  [0.32, 0.47],
  [0.26, 0.38],
  [0.66, 0.36],
  [0.72, 0.83],
  [0.25, 0.86],
];

/** Compares the 3D scene with the desktop capture, then checks the 2D sky after Space. */
const expectGallery = async (page: Page, reference: string, level: string): Promise<void> => {
  const { browser, desktop } = await captureWithDesktop(page, join(example, reference), level);
  expectDesktopPoints(browser, desktop, points, 'the 3D gallery');

  await page.keyboard.press('Space');
  // The far hill of the 2D sky shader, in dark purple over the orange sky.
  await expect
    .poll(
      async () => {
        const [r, g, b] = sample(await decodePng(page, await captureCanvas(page)), 0.08, 0.55);
        return g < 60 && b > r;
      },
      { timeout: 30_000 },
    )
    .toBe(true);
  await expect(page.locator('#error')).toBeHidden();
};

test('Standard WebGL2 draws the 3D gallery of the desktop capture and the 2D sky', async ({
  page,
}) => {
  await page.goto('/material-gallery-build/index.html?play&level=standard');
  await expectGallery(page, 'reference-2.png', 'Standard');
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('Full WebGPU draws the 3D gallery of the desktop capture and the 2D sky', async ({ page }) => {
  test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
  await playFull(page, '/material-gallery-build/index.html');
  await expectGallery(page, 'reference-full-2.png', 'Full');
  expect(await hasContext(page, 'webgpu')).toBe(true);
});
