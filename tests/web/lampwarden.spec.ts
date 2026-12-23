import { writeFile } from 'node:fs/promises';
import { expect, openTestPage, test } from './fixtures';
import {
  FEWEST_COLOURS,
  HALF_NIGHT_EXPOSURE,
  gameState,
  startLampwarden,
  stopLampwarden,
  waitForGameTime,
  waitForMainSceneExposure,
} from './lampwardenSteps';
import { captureCanvas, colourCount, decodePng } from './pngPixels';
import type { GameError, GameFiles } from './testPage';

/** The game time of the walk, in seconds. */
const WALK_SECONDS = 0.25;

/** The shortest walk to the right. In the tests, a walk of WALK_SECONDS goes about 1.1. */
const SHORTEST_WALK = 0.25;

test('Lampwarden draws through WebGL2, and its scripts move the warden after a key press', async ({
  page,
}) => {
  const capturedKeys = await startLampwarden(page, { hooks: true });
  expect(capturedKeys).toEqual(expect.arrayContaining(['KeyD', 'ArrowLeft', 'Space']));

  const canvas = page.locator('canvas');
  // winit gives the window title to the canvas, and the host never changes the title during a game.
  await expect(canvas).toHaveAttribute('alt', 'Lampwarden');

  const graphics = await page.evaluate(() => {
    const gl = window.phi.canvas.getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : null;
  });
  expect(graphics, 'the game draws through WebGL2').not.toBeNull();
  test.info().annotations.push({ type: 'graphics', description: String(graphics) });

  const [startX] = (await gameState(page)).positions.Warden;
  await page.keyboard.down('KeyD');
  await waitForGameTime(page, WALK_SECONDS);
  await page.keyboard.up('KeyD');
  const [walkedX] = (await gameState(page)).positions.Warden;
  expect(walkedX, 'the warden walks to the right').toBeGreaterThan(startX + SHORTEST_WALK);

  await waitForMainSceneExposure(page, HALF_NIGHT_EXPOSURE);
  // A stopped game draws no more frames, so the canvas keeps the last frame. On software graphics,
  // a screenshot of a running game waits for slow frames.
  await stopLampwarden(page);
  const picture = await captureCanvas(page);
  await writeFile(test.info().outputPath('lampwarden-walked.png'), picture);
  expect(
    colourCount(await decodePng(page, picture)),
    'the canvas shows a frame of the game',
  ).toBeGreaterThanOrEqual(FEWEST_COLOURS);
  // The window host gives the window title to the canvas. After many frames, it is still the
  // name of the game, because the game shows its messages on the screen.
  expect(await canvas.getAttribute('alt')).toBe('Lampwarden');
});

test('a missing scene gives the missing-file error with its path', async ({ page }) => {
  await openTestPage(page);
  const error = await page.evaluate(async () => {
    const { phi } = window;
    const files = { ...(await phi.lampwarden()), scenes: {} };
    try {
      await phi.start(phi.canvas, files, { onError: () => {} });
      return null;
    } catch (thrown) {
      const { kind, message } = thrown as GameError;
      return { kind, message };
    }
  });

  expect(error?.kind).toBe('missing-file');
  expect(error?.message).toContain('scenes/title.scn');
});

test('a font in phi.toml gives the missing-file error with its path', async ({ page }) => {
  await openTestPage(page);
  const error = await page.evaluate(async () => {
    const { phi } = window;
    const files = await phi.lampwarden();
    // Lampwarden has a [ui] table with its own font, and TOML refuses a second [ui] table.
    const manifest = files.manifest.replace('fonts = [', 'fonts = ["fonts/Extra.ttf", ');
    if (manifest === files.manifest) {
      throw new Error('phi.toml of Lampwarden has no fonts list');
    }
    try {
      await phi.start(phi.canvas, { ...files, manifest }, { onError: () => {} });
      return null;
    } catch (thrown) {
      const { kind, message } = thrown as GameError;
      return { kind, message };
    }
  });

  expect(error?.kind).toBe('missing-file');
  expect(error?.message).toContain('fonts/Extra.ttf');
});

test('scenes that are not an object give an error that says so', async ({ page }) => {
  await openTestPage(page);
  const error = await page.evaluate(async () => {
    const { phi } = window;
    const files = { ...(await phi.lampwarden()), scenes: 'scenes/title.scn' };
    try {
      await phi.start(phi.canvas, files as unknown as GameFiles, { onError: () => {} });
      return null;
    } catch (thrown) {
      const { kind, message } = thrown as GameError;
      return { kind, message };
    }
  });

  expect(error?.kind).toBe('engine');
  expect(error?.message).toContain('scenes');
});

test('a script that throws gives the script error with its message, and stops the game', async ({
  page,
  pageErrors,
}) => {
  await openTestPage(page);
  const { error, steps } = await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as { __phiStep: (payload: string) => string };
    const step = globals.__phiStep;
    let count = 0;
    let stepsAtThrow = 0;
    globals.__phiStep = (payload) => {
      count += 1;
      if (count > 30) {
        stepsAtThrow = stepsAtThrow || count;
        throw new Error('the test script failed');
      }
      return step(payload);
    };
    const failed = new Promise<GameError>((resolve, reject) => {
      phi
        .lampwarden()
        .then((files) => phi.start(phi.canvas, files, { onError: resolve }))
        .catch(reject);
    });
    const { kind, message } = await failed;
    // The game steps once in each animation frame, so ten frames show that it stopped.
    await new Promise<void>((resolve) => {
      const waitFrames = (left: number) => {
        if (left === 0) {
          resolve();
        } else {
          requestAnimationFrame(() => waitFrames(left - 1));
        }
      };
      waitFrames(10);
    });
    return { error: { kind, message }, steps: { atThrow: stepsAtThrow, later: count } };
  });

  expect(error.kind).toBe('script');
  expect(error.message).toContain('the test script failed');
  expect(steps.later, 'no step after the exception').toBe(steps.atThrow);
  expect(pageErrors).toEqual([expect.stringContaining('the test script failed')]);
  pageErrors.splice(0);
});

test('a script bundle of another protocol gives the script error before its first step', async ({
  page,
  pageErrors,
}) => {
  await openTestPage(page);
  const result = await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as {
      __phiStep: (payload: string) => string;
      __phiProtocolVersion: number;
    };
    globals.__phiProtocolVersion = 999;
    const step = globals.__phiStep;
    let steps = 0;
    globals.__phiStep = (payload) => {
      steps += 1;
      return step(payload);
    };
    const failed = new Promise<GameError | null>((resolve, reject) => {
      phi
        .lampwarden()
        .then((files) => phi.start(phi.canvas, files, { onError: resolve }))
        .catch(reject);
      // A game that runs gives no error, so the test stops waiting.
      setTimeout(() => resolve(null), 10_000);
    });
    const error = await failed;
    return { kind: error?.kind, message: error?.message, steps };
  });

  expect(result.kind).toBe('script');
  expect(result.message).toContain('uses script protocol 999');
  expect(result.steps).toBe(0);
  expect(pageErrors).toEqual([expect.stringContaining('uses script protocol 999')]);
  pageErrors.splice(0);
});

test('Escape does not stop a game in a page', async ({ page }) => {
  await openTestPage(page);
  await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as {
      __phiStep: (payload: string) => string;
      steps: number;
    };
    const step = globals.__phiStep;
    globals.steps = 0;
    globals.__phiStep = (payload) => {
      globals.steps += 1;
      return step(payload);
    };
    await phi.start(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
  });
  const steps = () => page.evaluate(() => (globalThis as unknown as { steps: number }).steps);

  await page.locator('canvas').focus();
  await page.keyboard.press('Escape');
  const afterEscape = await steps();

  await expect.poll(steps, { timeout: 15_000 }).toBeGreaterThan(afterEscape + 4);
});
