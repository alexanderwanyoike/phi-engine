import { writeFile } from 'node:fs/promises';
import { expect, openTestPage, test } from './fixtures';
import { FEWEST_COLOURS } from './lampwardenSteps';
import { colourCount, decodePng } from './pngPixels';
import type { HookedGame } from './testPage';

for (const level of ['Standard', 'Basic']) {
  test(`capture() gives a rendered Lampwarden frame on ${level}`, async ({ page }) => {
    await openTestPage(page, { hooks: true, backend: level === 'Basic' ? 'basic' : 'standard' });
    await page.evaluate(async () => {
      const game = await window.phi.steppedLampwarden();
      (globalThis as unknown as { game: HookedGame }).game = game;
    });
    // winit gives the canvas its size, and the renderer its size, after a resize event.
    await page.waitForFunction(() => {
      const { canvas } = window.phi;
      return canvas.width === canvas.clientWidth * window.devicePixelRatio;
    });
    const png = await page.evaluate(async () => {
      const { game } = globalThis as unknown as { game: HookedGame };
      // One second of the game lets the scripts set the scene, the lights and the menu.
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
    const sky = (pixels.width + pixels.width - 2) * 4;
    expect(pixels.data[sky + 2]).toBeGreaterThan(pixels.data[sky]);
    expect(pixels.data[sky + 3]).toBe(255);
  });
}
