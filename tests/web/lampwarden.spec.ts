import { expect, test as base, type Page } from '@playwright/test';
import type { GameError, GameFiles } from './testPage';

/** Fails each test that writes an error to the console of the page, or that throws in it. */
const test = base.extend<{ pageErrors: string[] }>({
  pageErrors: [
    async ({ page }, use) => {
      const errors: string[] = [];
      page.on('console', (message) => {
        if (message.type() === 'error') {
          errors.push(message.text());
        }
      });
      page.on('pageerror', (error) => errors.push(error.message));
      await use(errors);
      expect(errors).toEqual([]);
    },
    { auto: true },
  ],
});

/** Opens the test page, and waits until its module has loaded the engine. */
const openTestPage = async (page: Page): Promise<void> => {
  await page.goto('/');
  await page.waitForFunction(() => window.phi !== undefined);
};

/** The share of the pixels that differ between two PNG pictures of the same size. */
const changedShare = (page: Page, before: Buffer, after: Buffer): Promise<number> =>
  page.evaluate(
    async ([first, second]) => {
      const pixels = async (base64: string) => {
        const response = await fetch(`data:image/png;base64,${base64}`);
        const bitmap = await createImageBitmap(await response.blob());
        const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext('2d');
        if (!context) {
          throw new Error('no 2D context');
        }
        context.drawImage(bitmap, 0, 0);
        return context.getImageData(0, 0, bitmap.width, bitmap.height).data;
      };
      const [a, b] = await Promise.all([pixels(first), pixels(second)]);
      let changed = 0;
      for (let i = 0; i < a.length; i += 4) {
        const difference =
          Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]);
        if (difference > 24) {
          changed += 1;
        }
      }
      return changed / (a.length / 4);
    },
    [before.toString('base64'), after.toString('base64')],
  );

test('Lampwarden draws through WebGL2, and its scripts move the warden after a key press', async ({
  page,
}) => {
  await openTestPage(page);
  const capturedKeys = await page.evaluate(async () => {
    const { phi } = window;
    const game = await phi.start(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
    return game.capturedKeys();
  });
  expect(capturedKeys).toEqual(expect.arrayContaining(['KeyD', 'ArrowLeft', 'Space']));

  const canvas = page.locator('canvas');
  // The status display script writes this text to the HUD, and the window host gives it to the canvas.
  await expect(canvas).toHaveAttribute('alt', 'Lampwarden: Night 1 of 3, 0 of 5 lamps');

  const graphics = await page.evaluate(() => {
    const gl = window.phi.canvas.getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : null;
  });
  expect(graphics, 'the game draws through WebGL2').not.toBeNull();
  test.info().annotations.push({ type: 'graphics', description: String(graphics) });

  // The sky gets lighter at the start, so the test waits until the picture is still.
  let still = await canvas.screenshot();
  await expect
    .poll(
      async () => {
        const next = await canvas.screenshot();
        const change = await changedShare(page, still, next);
        still = next;
        return change;
      },
      { timeout: 30_000, intervals: [1000] },
    )
    .toBeLessThan(0.01);

  await canvas.focus();
  await page.keyboard.down('KeyD');
  // The camera follows the warden, so the walk moves the whole picture.
  await expect
    .poll(async () => changedShare(page, still, await canvas.screenshot()), {
      timeout: 30_000,
      intervals: [1000],
    })
    .toBeGreaterThan(0.2);
  await page.keyboard.up('KeyD');
  await canvas.screenshot({ path: test.info().outputPath('lampwarden-walked.png') });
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
  expect(error?.message).toContain('scenes/main.scene.json');
});

test('a font in phi.toml gives the missing-file error with its path', async ({ page }) => {
  await openTestPage(page);
  const error = await page.evaluate(async () => {
    const { phi } = window;
    const files = await phi.lampwarden();
    const manifest = `${files.manifest}\n[ui]\nfonts = ["fonts/Extra.ttf"]\n`;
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
    const files = { ...(await phi.lampwarden()), scenes: 'scenes/main.scene.json' };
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
});

test('a script bundle of another protocol gives the script error before its first step', async ({
  page,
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
