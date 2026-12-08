import { expect, test } from './fixtures';
import {
  FEWEST_COLOURS,
  mainSceneExposure,
  startLampwarden,
  stopLampwarden,
  waitForMainSceneExposure,
} from './lampwardenSteps';

test.use({ deviceScaleFactor: 2 });

const HALF_NIGHT_EXPOSURE = 0.5;

test('the Basic build draws Lampwarden to a 2D canvas', async ({ page }) => {
  const keys = await startLampwarden(page, { basic: true });
  expect(keys).toContain('KeyD');
  await waitForMainSceneExposure(page, HALF_NIGHT_EXPOSURE);
  expect(
    await mainSceneExposure(page),
    'the main scene fade has reached half of night exposure',
  ).toBeGreaterThanOrEqual(HALF_NIGHT_EXPOSURE);
  await stopLampwarden(page);

  const image = await page.evaluate(async () => {
    const { canvas } = window.phi;
    const context = canvas.getContext('2d');
    if (!context) return null;
    const picture = context.getImageData(0, 0, canvas.width, canvas.height);
    // Chromium's emulated scale can differ from the ResizeObserver device-pixel box.
    const physicalSize = await new Promise<number[]>((resolve) => {
      const observer = new ResizeObserver(([entry]) => {
        observer.disconnect();
        const { inlineSize, blockSize } = entry.devicePixelContentBoxSize[0];
        resolve([inlineSize, blockSize]);
      });
      observer.observe(canvas, { box: 'device-pixel-content-box' });
    });
    return {
      colours: new Set(new Uint32Array(picture.data.buffer)).size,
      backingSize: [canvas.width, canvas.height],
      physicalSize,
    };
  });
  expect(image?.backingSize).toEqual(image?.physicalSize);
  expect(image?.colours).toBeGreaterThanOrEqual(FEWEST_COLOURS);
});
