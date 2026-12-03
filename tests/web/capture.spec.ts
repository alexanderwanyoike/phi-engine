import { writeFile } from 'node:fs/promises';
import { expect, openTestPage, test } from './fixtures';
import { colourCount, decodePng } from './pngPixels';
import type { SteppedGame } from './testPage';

/**
 * An empty frame has one colour, such as the clear colour. The night courtyard of Lampwarden has
 * light, shadow, the HUD and its text, so it has many colours.
 */
const FEWEST_COLOURS = 500;

test('capture() reads a frame of Lampwarden back from the GPU, and the frame is not empty', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  await page.evaluate(async () => {
    const { phi } = window;
    if (!phi.startStepped) {
      throw new Error('the page has no engine with the test hooks');
    }
    const game = await phi.startStepped(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
    (globalThis as unknown as { game: SteppedGame }).game = game;
  });
  // winit gives the canvas its size, and the renderer its size, after a resize event.
  await page.waitForFunction(() => {
    const { canvas } = window.phi;
    return canvas.width === canvas.clientWidth * window.devicePixelRatio;
  });
  const png = await page.evaluate(async () => {
    const { game } = globalThis as unknown as { game: SteppedGame };
    // One second of the game lets the scripts set the scene, the lights and the HUD.
    await Array.from({ length: 60 }).reduce<Promise<void>>(async (before) => {
      await before;
      await game.stepFixed({});
    }, Promise.resolve());
    return Array.from(await game.capture());
  });
  const picture = Buffer.from(png);
  await writeFile(test.info().outputPath('lampwarden-capture.png'), picture);

  const pixels = await decodePng(page, picture);
  const canvas = await page.evaluate(() => [window.phi.canvas.width, window.phi.canvas.height]);
  expect([pixels.width, pixels.height]).toEqual(canvas);
  expect(colourCount(pixels)).toBeGreaterThanOrEqual(FEWEST_COLOURS);
});
