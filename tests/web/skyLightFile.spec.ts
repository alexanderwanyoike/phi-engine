import { join } from 'node:path';
import { captureWithDesktop, expectDesktopPoints, hasContext, type Point } from './desktopCapture';
import { expect, test } from './fixtures';
import { sample } from './pngPixels';

const fixture = join(import.meta.dirname, 'fixtures/sky-light-file');

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

/** Points on the rough sphere (left) and the smooth metal sphere (right), with their face colour. */
const faces: [Point, 'red' | 'green' | 'blue' | 'yellow'][] = [
  [[0.375, 0.49], 'yellow'],
  [[0.455, 0.49], 'red'],
  [[0.625, 0.49], 'yellow'],
  [[0.56, 0.5], 'blue'],
  [[0.71, 0.5], 'red'],
  [[0.625, 0.38], 'green'],
];

const channels = { red: [0], green: [1], blue: [2], yellow: [0, 1] };

test('Standard WebGL2 lights the spheres with the faces of the sky light file', async ({
  page,
}) => {
  await page.goto('/sky-light-file-build/index.html?play&level=standard');
  const { browser, desktop } = await captureWithDesktop(
    page,
    join(fixture, 'reference-2.png'),
    'Standard',
  );
  expectDesktopPoints(
    browser,
    desktop,
    faces.map(([point]) => point),
    'the sphere',
  );
  for (const [[u, v], face] of faces) {
    const pixel = sample(browser, u, v);
    const lit = channels[face];
    const dark = [0, 1, 2].filter((channel) => !lit.includes(channel));
    // The gradient sky light is grey, so a browser that drops the file has no dark channel.
    for (const channel of dark) {
      expect(pixel[channel], `${face} at ${u},${v} is ${pixel.join(',')}`).toBeLessThan(60);
    }
    for (const channel of lit) {
      expect(pixel[channel], `${face} at ${u},${v} is ${pixel.join(',')}`).toBeGreaterThan(180);
    }
  }
  expect(await hasContext(page, 'webgl2')).toBe(true);
});
