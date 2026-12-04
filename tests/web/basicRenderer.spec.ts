import { expect, test } from './fixtures';
import { FEWEST_COLOURS, startLampwarden, stopLampwarden } from './lampwardenSteps';

test.use({ deviceScaleFactor: 2 });

test('the Basic build draws Lampwarden to a 2D canvas', async ({ page }) => {
  const keys = await startLampwarden(page, { basic: true });
  expect(keys).toContain('KeyD');
  await stopLampwarden(page);

  const image = await page.evaluate(() => {
    const { canvas } = window.phi;
    const context = canvas.getContext('2d');
    if (!context) return null;
    const picture = context.getImageData(0, 0, canvas.width, canvas.height);
    const size = canvas.getBoundingClientRect();
    return {
      colours: new Set(new Uint32Array(picture.data.buffer)).size,
      backingSize: [canvas.width, canvas.height],
      physicalSize: [size.width, size.height].map((length) =>
        Math.round(length * window.devicePixelRatio),
      ),
    };
  });
  expect(image?.backingSize).toEqual(image?.physicalSize);
  expect(image?.colours).toBeGreaterThanOrEqual(FEWEST_COLOURS);
});
