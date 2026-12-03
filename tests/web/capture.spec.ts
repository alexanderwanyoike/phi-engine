import { writeFile } from 'node:fs/promises';
import { expect, openTestPage, test } from './fixtures';
import { colourCount, decodePng } from './pngPixels';

/**
 * An empty frame has one colour, such as the clear colour. The night courtyard of Lampwarden has
 * light, shadow, the HUD and its text, so it has many colours.
 */
const FEWEST_COLOURS = 500;

test('capture() reads a frame of Lampwarden back from the GPU, and the frame is not empty', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  const png = await page.evaluate(async () => {
    const { phi } = window;
    if (!phi.startStepped) {
      throw new Error('the page has no engine with the test hooks');
    }
    const game = await phi.startStepped(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
    // One second of the game lets the scripts set the scene, the lights and the HUD.
    await Array.from({ length: 60 }).reduce<Promise<void>>(async (before) => {
      await before;
      await game.stepFixed({});
    }, Promise.resolve());
    const frame = await game.capture();
    return Array.from(frame);
  });
  const picture = Buffer.from(png);
  await writeFile(test.info().outputPath('lampwarden-capture.png'), picture);

  const pixels = await decodePng(page, picture);
  const canvas = await page.evaluate(() => [window.phi.canvas.width, window.phi.canvas.height]);
  expect([pixels.width, pixels.height]).toEqual(canvas);
  expect(colourCount(pixels)).toBeGreaterThanOrEqual(FEWEST_COLOURS);
});
