import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';
import {
  differingPixels,
  type FixtureLevel,
  type ModelFixture,
  openModelFixture,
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
  const actual = await page.evaluate(
    async ({ gameFiles, basic }) => {
      const { canvas } = window.phi;
      const game = await window.phi.startStepped(canvas, gameFiles, {
        onError: (error) => {
          throw error;
        },
      });
      try {
        await game.stepFixed({});
        await game.stepFixed({});
        const backend = basic
          ? canvas.getContext('2d') !== null
          : canvas.getContext('webgl2') !== null;
        const still = Array.from(await game.capture());
        await game.stepFixed({ actions: { animate: true } });
        await Array.from({ length: 15 }, () => ({})).reduce<Promise<void>>(async (previous) => {
          await previous;
          await game.stepFixed({});
        }, Promise.resolve());
        return { backend, still, walking: Array.from(await game.capture()) };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, basic: level === 'basic' },
  );
  expect(actual.backend).toBe(true);
  const still = Buffer.from(actual.still);
  const walking = Buffer.from(actual.walking);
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
