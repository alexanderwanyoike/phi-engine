import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { captureWithDesktop, expectDesktopPoints, hasContext, type Point } from './desktopCapture';
import { expect, openTestPage, test } from './fixtures';
import { decodePng, sample, type Pixels } from './pngPixels';
import type { GameFiles } from './testPage';

const fixture = join(import.meta.dirname, 'fixtures/fonts');
const buildFolder = join(import.meta.dirname, 'page/fonts-build');
const build = '/fonts-build/index.html';
const scene = 'scenes/main.scn';
const fonts = ['fonts/Bangers-Regular.ttf', 'fonts/CapFromH-Regular.ttf'];

test.use({ viewport: { width: 640, height: 400 }, deviceScaleFactor: 1 });

/** The share of pixels with a channel that differs by more than 48 between the two pictures. */
const differentShare = (browser: Pixels, desktop: Pixels): number => {
  let different = 0;
  for (let i = 0; i < browser.data.length; i += 4) {
    if ([0, 1, 2].some((c) => Math.abs(browser.data[i + c] - desktop.data[i + c]) > 48)) {
      different += 1;
    }
  }
  return different / (browser.data.length / 4);
};

/** The share of pixels that are brighter than the dark background, so text is there. */
const inkShare = ({ data }: Pixels): number => {
  let ink = 0;
  for (let i = 0; i < data.length; i += 4) {
    if (data[i] + data[i + 1] + data[i + 2] > 300) ink += 1;
  }
  return ink / (data.length / 4);
};

/**
 * Starts the built fixture on the Standard test page, steps it two times as the desktop
 * reference does, and gives the frame from the renderer. The frame has only what the game draws.
 */
const captureFrame = async (page: Page): Promise<Buffer> => {
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(buildFolder, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  const files: Omit<GameFiles, 'fonts'> = {
    manifest: await readFile(join(buildFolder, 'game/phi.toml'), 'utf8'),
    scenes: { [scene]: await readFile(join(buildFolder, 'game', scene), 'utf8') },
    prefabs: {},
    assets: [],
  };
  const fontBytes: Record<string, number[]> = Object.fromEntries(
    await Promise.all(
      fonts.map(async (path): Promise<[string, number[]]> => [
        path,
        Array.from(await readFile(join(buildFolder, 'game', path))),
      ]),
    ),
  );
  await openTestPage(page, { hooks: true, backend: 'standard' });
  const { webgl2, png } = await page.evaluate(
    async ({ gameFiles, fontFiles }) => {
      const { canvas } = window.phi;
      const game = await window.phi.startStepped(
        canvas,
        {
          ...gameFiles,
          fonts: Object.fromEntries(
            Object.entries(fontFiles).map(([path, bytes]) => [path, Uint8Array.from(bytes)]),
          ),
        },
        {
          onError: (error) => {
            throw error;
          },
        },
      );
      try {
        await game.stepFixed({});
        await game.stepFixed({});
        return {
          webgl2: canvas.getContext('webgl2') !== null,
          png: Array.from(await game.capture()),
        };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, fontFiles: fontBytes },
  );
  expect(webgl2).toBe(true);
  return Buffer.from(png);
};

test('Standard WebGL2 draws the project fonts as the desktop does', async ({ page }) => {
  const frame = await captureFrame(page);
  const reference = await readFile(join(fixture, 'reference-2.png'));
  // The CI artifact keeps the output folder of a failed test.
  await writeFile(test.info().outputPath('Standard-browser.png'), frame);
  await writeFile(test.info().outputPath('Standard-desktop.png'), reference);
  const browser = await decodePng(page, frame);
  const desktop = await decodePng(page, reference);
  expect([browser.width, browser.height]).toEqual([640, 400]);
  expect([desktop.width, desktop.height]).toEqual([640, 400]);
  // Three lines of text, so a picture with no text does not match by chance.
  expect(inkShare(desktop)).toBeGreaterThan(0.01);
  expect(differentShare(browser, desktop)).toBeLessThan(0.005);
});

/** Points in the stems of G, M, E, O and R of the Bangers title, and in the four Cap From H boxes. */
const letterPoints: readonly Point[] = [
  [0.318, 0.3812],
  [0.4367, 0.3812],
  [0.4805, 0.3812],
  [0.5352, 0.3812],
  [0.6617, 0.3812],
  [0.4219, 0.5762],
  [0.475, 0.5762],
  [0.5266, 0.5762],
  [0.5797, 0.5762],
];
const backgroundPoint: Point = [0.5, 0.9];

test('the loader page fetches the font files of phi.toml and draws the title with them', async ({
  page,
}) => {
  await page.goto(`${build}?play&level=standard`);
  const { browser, desktop } = await captureWithDesktop(
    page,
    join(fixture, 'reference-2.png'),
    'Standard-loader',
  );
  // A point on the background of the reference would also match a picture without the fonts.
  for (const [u, v] of letterPoints) {
    expect(
      sample(desktop, u, v).reduce((sum, channel) => sum + channel),
      `${u},${v}`,
    ).toBeGreaterThan(600);
  }
  // The loader focuses the canvas and outlines its edge, so the points stay inside.
  expectDesktopPoints(browser, desktop, letterPoints, 'the letter');
  expectDesktopPoints(browser, desktop, [backgroundPoint], 'the background');
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('a font file that the host does not give stops the game with missing-file', async ({
  page,
  pageErrors,
}) => {
  // The second font of phi.toml, so the error names the file that the host did not give.
  await page.route('**/fonts-build/game/fonts/CapFromH-Regular.ttf', (route) =>
    route.fulfill({ status: 404 }),
  );
  await page.goto(`${build}?play&level=standard`);
  await expect(page.locator('#error')).toBeVisible({ timeout: 30_000 });
  await expect(page.locator('#error-title')).toHaveText('A game file is missing');
  await expect(page.locator('#error-message')).toContainText('fonts/CapFromH-Regular.ttf');
  // The browser writes each failed download to the console.
  expect(pageErrors).toEqual([expect.stringContaining('404')]);
  pageErrors.splice(0);
});
