import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';
import { captureCanvas, decodePng, sample } from './pngPixels';
import type { GameFiles, HookedGame } from './testPage';

const build = join(import.meta.dirname, 'page/meshy-build');
const fixture = join(import.meta.dirname, 'fixtures/meshy');
const asset = 'assets/models/meshy.glb';
const scene = 'scenes/main.scn';

test('the packaged loader requests the generated model and starts the game', async ({ page }) => {
  await page.goto('/meshy-build/index.html?level=standard');
  const response = page.waitForResponse(`**/meshy-build/game/${asset}`);
  await page.getByRole('button', { name: 'Play' }).click();
  expect((await response).status()).toBe(200);
  await expect(page.locator('canvas')).toBeFocused();
  await expect(page.getByRole('alert')).toBeHidden();
});

test('Chrome captures the Meshy-sized model from the packaged GLB', async ({ page }) => {
  const modelPath = join(build, 'game', asset);
  const model = await readFile(modelPath);
  expect(model.equals(await readFile(join(fixture, asset)))).toBe(true);
  const inventory = JSON.parse(await readFile(join(build, 'files.json'), 'utf8')) as {
    files: { path: string; size: number }[];
  };
  expect(inventory.files).toContainEqual(
    expect.objectContaining({ path: `game/${asset}`, size: model.length }),
  );
  const files: GameFiles = {
    manifest: await readFile(join(build, 'game/phi.toml'), 'utf8'),
    assets: inventory.files
      .filter(({ path }) => path.startsWith('game/assets/'))
      .map(({ path }) => path.slice('game/'.length)),
    scenes: { [scene]: await readFile(join(build, 'game', scene), 'utf8') },
    prefabs: {},
  };

  let requests = 0;
  await page.route(`**/game/${asset}`, (route) => {
    requests += 1;
    return route.fulfill({ body: model, contentType: 'model/gltf-binary' });
  });
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(build, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  await page.evaluate(async (gameFiles) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameFiles, {
      onError: (error) => {
        throw error;
      },
    });
    (globalThis as unknown as { game: HookedGame }).game = game;
  }, files);
  await page.waitForFunction(() => {
    const { canvas } = window.phi;
    return canvas.width === canvas.clientWidth * window.devicePixelRatio;
  });
  const { png, ring } = await page.evaluate(async () => {
    const { game } = globalThis as unknown as { game: HookedGame };
    try {
      await game.stepFixed({});
      return { png: Array.from(await game.capture()), ring: (await game.state()).positions.Ring };
    } finally {
      game.stop();
    }
  });
  expect(requests).toBe(1);
  expect(ring).toEqual([0, 0, 0]);

  const picture = Buffer.from(png);
  await writeFile(test.info().outputPath('meshy-chrome.png'), picture);
  const { data, width, height } = await decodePng(page, picture);
  let warmPixels = 0;
  let cyanPixels = 0;
  for (let i = 0; i < data.length; i += 4) {
    if (data[i] > data[i + 1] + 20 && data[i] > data[i + 2] + 20) warmPixels += 1;
    if (
      data[i + 1] > 130 &&
      data[i + 2] > 130 &&
      data[i + 1] > data[i] + 45 &&
      data[i + 2] > data[i] + 45
    )
      cyanPixels += 1;
  }
  expect(warmPixels).toBeGreaterThan(5_000);
  expect(cyanPixels).toBeGreaterThan(500);
  const center = (Math.floor(height / 2) * width + Math.floor(width / 2)) * 4;
  expect(data[center + 2]).toBeGreaterThan(data[center]);
});

/**
 * Points on the ring where the grooves of the normal map change the desktop capture by more than
 * 90: two on the dark side of a groove and one on its lit side.
 */
const grooves = [
  [0.709, 0.565],
  [0.322, 0.32],
  [0.284, 0.43],
] as const;

test.describe('Standard WebGL2', () => {
  test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

  test('draws the normal map of the Meshy model as the desktop capture does', async ({ page }) => {
    await page.goto('/meshy-build/index.html?play&level=standard');
    await expect(page.locator('canvas')).toBeFocused({ timeout: 30_000 });
    // WebGL validation can report an error after the first frame.
    await page.evaluate(
      () =>
        new Promise<void>((resolve) => {
          requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
        }),
    );
    await expect(page.getByRole('alert')).toBeHidden();
    const image = await captureCanvas(page);
    await test.info().attach('Standard', { body: image, contentType: 'image/png' });
    const browser = await decodePng(page, image);
    const desktop = await decodePng(page, await readFile(join(fixture, 'reference-2.png')));
    expect([browser.width, browser.height]).toEqual([desktop.width, desktop.height]);
    for (const [u, v] of grooves) {
      const expected = sample(desktop, u, v);
      const actual = sample(browser, u, v);
      actual.forEach((value, i) =>
        expect(
          Math.abs(value - expected[i]),
          `the ring ${actual.join(',')} differs from ${expected.join(',')} at ${u},${v}`,
        ).toBeLessThanOrEqual(12),
      );
    }
  });
});
