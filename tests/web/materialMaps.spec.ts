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
import { sample } from './pngPixels';
import { swiftShaderLaunchOptions } from './swiftShaderWebGpu';

const fixture = join(import.meta.dirname, 'fixtures/material-maps');

test.use({
  viewport: { width: 640, height: 360 },
  deviceScaleFactor: 1,
  launchOptions: swiftShaderLaunchOptions,
});

/** Two points on the plane with the metal, rough and occlusion maps. */
const mapped: Point[] = [
  [0.3, 0.6],
  [0.24, 0.5],
];
/** The middle plane has only the occlusion map, and the right plane has no map. */
const occluded: Point = [0.5, 0.5];
const plain: Point = [0.71, 0.5];

const difference = (a: number[], b: number[]): number =>
  a.reduce((sum, value, i) => sum + Math.abs(value - b[i]), 0);

/** Compares the planes with the desktop capture of the level, and checks that the maps show. */
const expectMaps = async (page: Page, reference: string, level: string): Promise<void> => {
  const { browser, desktop } = await captureWithDesktop(page, join(fixture, reference), level);
  expectDesktopPoints(browser, desktop, [...mapped, occluded, plain], 'the plane');
  const plainColour = sample(desktop, ...plain);
  for (const [u, v] of mapped) {
    // The maps make a smooth metal with a bright reflection, so a browser that drops the maps
    // draws the colour of the plain plane and misses the desktop colour.
    expect(difference(sample(desktop, u, v), plainColour)).toBeGreaterThan(60);
  }
  // The occlusion map darkens the ambient light, so a browser that drops it draws the plain colour.
  expect(difference(sample(desktop, ...occluded), plainColour)).toBeGreaterThan(60);
};

test('Standard WebGL2 draws the metal, rough and occlusion maps of the desktop capture', async ({
  page,
}) => {
  await page.goto('/material-maps-build/index.html?play&level=standard');
  await expectMaps(page, 'reference-2.png', 'Standard');
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('Full WebGPU draws the metal, rough and occlusion maps of the desktop capture', async ({
  page,
}) => {
  test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
  await playFull(page, '/material-maps-build/index.html');
  await expectMaps(page, 'reference-full-2.png', 'Full');
  expect(await hasContext(page, 'webgpu')).toBe(true);
});
