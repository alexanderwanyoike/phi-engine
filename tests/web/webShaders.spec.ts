import { expect, test } from './fixtures';
import { captureCanvas, decodePng } from './pngPixels';

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

test('Standard loads only its compiled shaders and draws the mesh and screen effects', async ({
  page,
}) => {
  const requests: string[] = [];
  page.on('request', (request) => requests.push(new URL(request.url()).pathname));
  await page.goto('/shader-build/index.html?play&level=standard');
  await expect(page.locator('canvas')).toBeFocused();
  // WebGL validation can report an error after the first frame.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
  await expect(page.locator('#error')).toBeHidden();
  expect(requests.filter((path) => path.endsWith('.wasm'))).toEqual([
    '/shader-build/phi_web_bg.wasm',
  ]);
  const image = await captureCanvas(page);
  await test.info().attach('Standard', { body: image, contentType: 'image/png' });
  const { data, width, height } = await decodePng(page, image);
  const centre = 4 * (Math.floor(height / 2) * width + Math.floor(width / 2));
  expect(data[centre]).toBeGreaterThan(180);
  expect(data[centre + 1]).toBeLessThan(30);
  expect(data[centre + 2]).toBeLessThan(30);
  const sky = 4 * (Math.floor(height / 4) * width + Math.floor(width / 4));
  expect(data[sky]).toBeLessThan(12);
  expect(data[sky + 1]).toBeLessThan(12);
  expect(data[sky + 2]).toBeGreaterThan(243);
  const files = requests.filter((path) => path.endsWith('.wgsl'));
  for (const suffix of [
    'paint.wesl.forward',
    'paint.wesl.shadow',
    'hull.wesl.pass',
    'edge.wesl.screen',
    'sky.wesl.sky',
  ]) {
    expect(files).toContain(`/shader-build/game/composed/assets/${suffix}.standard.wgsl`);
  }
  expect(files.every((path) => path.endsWith('.standard.wgsl'))).toBe(true);
  expect(requests.some((path) => path.endsWith('.wesl'))).toBe(false);
});
