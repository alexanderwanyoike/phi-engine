import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';
import { decodePng, type Pixels } from './pngPixels';
import type { GameFiles } from './testPage';

const build = join(import.meta.dirname, 'page/portal-build');
const fixture = join(import.meta.dirname, 'fixtures/portal');
const scene = 'scenes/main.scn';
const captureFrames = [2, 4, 6];

test.use({ viewport: { width: 640, height: 360 }, deviceScaleFactor: 1 });

// ACES and sRGB applied to the linear clear and emissive colours of the fixture.
const orange = [221, 162, 54];
const background = [30, 55, 77];
const red = [225, 85, 49];
const green = [59, 215, 123];

const sample = ({ width, height, data }: Pixels, u: number, v: number): number[] => {
  const offset = (Math.floor(v * height) * width + Math.floor(u * width)) * 4;
  return Array.from(data.subarray(offset, offset + 3));
};

const close = (actual: number[], expected: number[], tolerance: number): void => {
  actual.forEach((value, i) =>
    expect(
      Math.abs(value - expected[i]),
      `${actual.join(',')} differs from ${expected.join(',')}`,
    ).toBeLessThanOrEqual(tolerance),
  );
};

test('Standard WebGL2 draws the portal view, clips the blocker and filters its layers', async ({
  page,
}) => {
  const files: GameFiles = {
    manifest: await readFile(join(build, 'game/phi.toml'), 'utf8'),
    scenes: { [scene]: await readFile(join(build, 'game', scene), 'utf8') },
    assets: [],
    prefabs: {},
  };
  await page.route('**/build/game/shim.js', (route) =>
    route.fulfill({ path: join(build, 'game/shim.js'), contentType: 'text/javascript' }),
  );
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(build, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true });
  const actual = await page.evaluate(
    async ({ gameFiles, frames }) => {
      const { canvas } = window.phi;
      canvas.style.height = '360px';
      const game = await window.phi.startStepped(canvas, gameFiles, {
        onError: (error) => {
          throw error;
        },
      });
      try {
        const webgl2 = canvas.getContext('webgl2') !== null;
        const captures: number[][] = [];
        await Array.from({ length: frames[frames.length - 1] }, (_, i) => i + 1).reduce<
          Promise<void>
        >(async (previous, frame) => {
          await previous;
          await game.stepFixed({});
          if (frames.includes(frame)) captures.push(Array.from(await game.capture()));
        }, Promise.resolve());
        return { webgl2, captures };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, frames: captureFrames },
  );
  expect(actual.webgl2).toBe(true);
  expect(actual.captures).toHaveLength(captureFrames.length);
  const expectedColours = [
    [orange, orange, orange],
    [background, red, green],
    [background, red, background],
  ];
  const points = [
    [0.5, 0.5],
    [0.4, 0.5],
    [0.59, 0.48],
  ];
  await Promise.all(
    captureFrames.map(async (frame, index) => {
      const picture = Buffer.from(actual.captures[index]);
      await writeFile(test.info().outputPath(`portal-chrome-${frame}.png`), picture);
      const desktop = await decodePng(
        page,
        await readFile(join(fixture, `reference-${frame}.png`)),
      );
      const browser = await decodePng(page, picture);
      expect([desktop.width, desktop.height]).toEqual([640, 360]);
      expect([browser.width, browser.height]).toEqual([640, 360]);
      points.forEach(([u, v], point) => {
        const colour = expectedColours[index][point];
        const reference = sample(desktop, u, v);
        close(reference, colour, 4);
        close(sample(browser, u, v), reference, 12);
      });
    }),
  );
});
