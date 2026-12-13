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
import { decodePng, type Pixels } from './pngPixels';

const animation: ModelFixture = {
  build: join(import.meta.dirname, 'page/animation-build'),
  folder: join(import.meta.dirname, 'fixtures/animation'),
  asset: 'assets/models/strip.glb',
  scene: 'scenes/main.scn',
};

test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

const expectBothModelsAndMount = ({ data, width }: Pixels): void => {
  let greenLeft = 0;
  let greenRight = 0;
  let orange = 0;
  for (let i = 0; i < data.length; i += 4) {
    const [red, green, blue] = data.subarray(i, i + 3);
    if (green > 100 && green > red + 40 && green > blue + 20) {
      if ((i / 4) % width < width / 2) greenLeft += 1;
      else greenRight += 1;
    }
    if (red > 120 && red > green + 30 && green > blue + 20) orange += 1;
  }
  expect(greenLeft).toBeGreaterThan(10_000);
  expect(greenRight).toBeGreaterThan(10_000);
  expect(orange).toBeGreaterThan(300);
};

const compareClipPose = async (page: Page, level: FixtureLevel): Promise<void> => {
  const { files, reference } = await openModelFixture(page, animation, level);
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
        const before = (await game.state()).worldTransforms3d?.mount;
        await game.stepFixed({ actions: { animate: true } });
        await Array.from({ length: 15 }, () => ({})).reduce<Promise<void>>(async (previous) => {
          await previous;
          await game.stepFixed({});
        }, Promise.resolve());
        return {
          backend,
          still,
          moving: Array.from(await game.capture()),
          before,
          after: (await game.state()).worldTransforms3d?.mount,
        };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, basic: level === 'basic' },
  );
  expect(actual.backend).toBe(true);
  const still = Buffer.from(actual.still);
  const moving = Buffer.from(actual.moving);
  await writeFile(test.info().outputPath(`animation-${level}.png`), still);
  await writeFile(test.info().outputPath(`animation-${level}-moving.png`), moving);
  const expectedPixels = await decodePng(page, reference);
  const stillPixels = await decodePng(page, still);
  const movingPixels = await decodePng(page, moving);
  expect(expectedPixels.width).toBe(640);
  expect(expectedPixels.height).toBe(400);
  expectBothModelsAndMount(expectedPixels);
  expectBothModelsAndMount(stillPixels);
  expect(differingPixels(expectedPixels, stillPixels, 12)).toBeLessThanOrEqual(1024);
  expect(differingPixels(stillPixels, movingPixels, 12)).toBeGreaterThan(1000);
  expect(actual.before).toBeDefined();
  expect(actual.after).toBeDefined();
  expect(actual.after).not.toEqual(actual.before);
};

test('Standard WebGL2 draws the clip pose of the desktop reference', async ({ page }) => {
  await compareClipPose(page, 'standard');
});

test('Basic draws the clip pose of the desktop reference', async ({ page }) => {
  await compareClipPose(page, 'basic');
});
