import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { decodePng, type Pixels } from './pngPixels';
import type { GameFiles } from './testPage';

const build = join(import.meta.dirname, 'page/animation-build');
const fixture = join(import.meta.dirname, 'fixtures/animation');
const asset = 'assets/models/strip.glb';
const scene = 'scenes/main.scn';

test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

const differingPixels = (a: Pixels, b: Pixels, tolerance: number): number => {
  expect([a.width, a.height]).toEqual([b.width, b.height]);
  let count = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    if (
      Math.abs(a.data[i] - b.data[i]) > tolerance ||
      Math.abs(a.data[i + 1] - b.data[i + 1]) > tolerance ||
      Math.abs(a.data[i + 2] - b.data[i + 2]) > tolerance
    ) {
      count += 1;
    }
  }
  return count;
};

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

const compareClipPose = async (page: Page, level: 'standard' | 'basic'): Promise<void> => {
  const levels: unknown = JSON.parse(
    await readFile(join(fixture, 'reference-levels.json'), 'utf8'),
  );
  expect(levels).toEqual({ standard: 'standard', basic: 'basic' });
  const reference = await readFile(join(fixture, `reference-${level}.png`));
  const model = await readFile(join(build, 'game', asset));
  expect(model.equals(await readFile(join(fixture, asset)))).toBe(true);
  const files: GameFiles = {
    manifest: await readFile(join(build, 'game/phi.toml'), 'utf8'),
    assets: [asset],
    scenes: { [scene]: await readFile(join(build, 'game', scene), 'utf8') },
    prefabs: {},
  };

  await page.route(`**/game/${asset}`, (route) =>
    route.fulfill({ body: model, contentType: 'model/gltf-binary' }),
  );
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(build, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true, basic: level === 'basic' });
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
