import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';
import {
  differingPixels,
  type FixtureLevel,
  type ModelFixture,
  openModelFixture,
  runAnimate,
} from './modelFixture';
import { decodePng } from './pngPixels';

const layers: ModelFixture = {
  build: join(import.meta.dirname, 'page/layers-build'),
  folder: join(import.meta.dirname, 'fixtures/layers'),
  asset: 'assets/models/block.glb',
  scene: 'scenes/main.scn',
};

test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

const compareAimOverWalk = async (page: Page, level: FixtureLevel): Promise<void> => {
  const { files, reference } = await openModelFixture(page, layers, level);
  const { still, moving: walking } = await runAnimate(page, files, level);
  await writeFile(test.info().outputPath(`layers-${level}.png`), still);
  await writeFile(test.info().outputPath(`layers-${level}-walking.png`), walking);
  const expectedPixels = await decodePng(page, reference);
  const stillPixels = await decodePng(page, still);
  expect([expectedPixels.width, expectedPixels.height]).toEqual([640, 400]);
  expect(differingPixels(expectedPixels, stillPixels, 12)).toBeLessThanOrEqual(1024);
  expect(differingPixels(stillPixels, await decodePng(page, walking), 12)).toBeGreaterThan(1000);
};

test('Standard WebGL2 draws the aim layer over the walk like the desktop reference', async ({
  page,
}) => {
  await compareAimOverWalk(page, 'standard');
});

test('Basic draws the aim layer over the walk like the desktop reference', async ({ page }) => {
  await compareAimOverWalk(page, 'basic');
});
