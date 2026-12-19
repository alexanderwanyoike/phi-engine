import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  captureWithDesktop,
  expectDesktopPoints,
  hasContext,
  playFull,
  type Point,
} from './desktopCapture';
import { expect, openTestPage, test } from './fixtures';
import { decodePng } from './pngPixels';
import { swiftShaderLaunchOptions } from './swiftShaderWebGpu';
import type { GameFiles, HookedGame } from './testPage';

test.use({ launchOptions: swiftShaderLaunchOptions });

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
 * Points on the ring where the grooves of the normal map change the desktop Standard and Full
 * captures by more than 90. Two are on the dark side of a groove and one is on its lit side. The
 * `phi_render_wgpu` test `meshy_model.rs` checks these points against a capture with no map.
 */
const grooves: Point[] = [
  [0.709, 0.565],
  [0.322, 0.32],
  [0.284, 0.43],
];

test.describe('normal map', () => {
  test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

  test('Standard WebGL2 draws the normal map of the Meshy model as the desktop capture does', async ({
    page,
  }) => {
    await page.goto('/meshy-build/index.html?play&level=standard');
    const { browser, desktop } = await captureWithDesktop(
      page,
      join(fixture, 'reference-2.png'),
      'Standard',
    );
    expectDesktopPoints(browser, desktop, grooves, 'the ring');
    expect(await hasContext(page, 'webgl2')).toBe(true);
  });

  test('Full WebGPU draws the normal map of the Meshy model as the desktop capture does', async ({
    page,
  }) => {
    test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
    await playFull(page, '/meshy-build/index.html');
    const { browser, desktop } = await captureWithDesktop(
      page,
      join(fixture, 'reference-full-2.png'),
      'Full',
    );
    expectDesktopPoints(browser, desktop, grooves, 'the ring');
    expect(await hasContext(page, 'webgpu')).toBe(true);
  });
});
