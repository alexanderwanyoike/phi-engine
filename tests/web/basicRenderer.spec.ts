import { expect, test } from './fixtures';
import { FEWEST_COLOURS, startLampwarden, stopLampwarden } from './lampwardenSteps';

test('the Basic build draws Lampwarden to a 2D canvas', async ({ page }) => {
  const keys = await startLampwarden(page, { basic: true });
  expect(keys).toContain('KeyD');
  await stopLampwarden(page);

  const colours = await page.evaluate(() => {
    const { canvas } = window.phi;
    const context = canvas.getContext('2d');
    if (!context) return 0;
    const picture = context.getImageData(0, 0, canvas.width, canvas.height);
    return new Set(new Uint32Array(picture.data.buffer)).size;
  });
  expect(colours).toBeGreaterThanOrEqual(FEWEST_COLOURS);
});
