import { expect, test as base, type Page } from '@playwright/test';
import type { GameError } from './testPage';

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
  await page.goto('/');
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
  await expect(canvas).toHaveAttribute('alt', /Night 1 of 3, 0 of 5 lamps/);

  const graphics = await page.evaluate(() => {
    const gl = window.phi.canvas.getContext('webgl2');
    const info = gl?.getExtension('WEBGL_debug_renderer_info');
    return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : null;
  });
  expect(graphics, 'the game draws through WebGL2').not.toBeNull();
  test.info().annotations.push({ type: 'graphics', description: String(graphics) });

  const first = await canvas.screenshot();
  await page.waitForTimeout(1000);
  const idle = await canvas.screenshot();
  await canvas.focus();
  await page.keyboard.down('KeyD');
  await page.waitForTimeout(1500);
  await page.keyboard.up('KeyD');
  const moved = await canvas.screenshot({ path: test.info().outputPath('lampwarden-moved.png') });

  const idleChange = await changedShare(page, first, idle);
  const walkChange = await changedShare(page, idle, moved);
  // The camera follows the warden, so a walk changes much more of the picture than the flames do.
  expect(walkChange).toBeGreaterThan(Math.max(0.2, 4 * idleChange));
});

test('a missing scene gives the missing-file error with its path', async ({ page }) => {
  await page.goto('/');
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

test('a script that throws gives the script error with its message, and stops the game', async ({
  page,
}) => {
  await page.goto('/');
  const { error, steps } = await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as { __phiStep: (payload: string) => string };
    const step = globals.__phiStep;
    let count = 0;
    globals.__phiStep = (payload) => {
      count += 1;
      if (count > 30) {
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
    const stepsAtError = count;
    await new Promise((resolve) => {
      setTimeout(resolve, 500);
    });
    return { error: { kind, message }, steps: { atError: stepsAtError, later: count } };
  });

  expect(error.kind).toBe('script');
  expect(error.message).toContain('the test script failed');
  expect(steps.later, 'no step after the error').toBe(steps.atError);
});
