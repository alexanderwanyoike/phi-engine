import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import {
  captureWithDesktop,
  expectDesktopPoints,
  hasContext,
  playFull,
  type Point,
} from './desktopCapture';
import { expect, openTestPage, test } from './fixtures';
import { decodePng, sample, type Pixels } from './pngPixels';
import { swiftShaderLaunchOptions } from './swiftShaderWebGpu';
import type { GameFiles } from './testPage';

/** The checked-in captures of the desktop, which `project_fonts.rs` keeps current. */
const captures = join(import.meta.dirname, 'fixtures/fonts/captures');
const buildFolder = join(import.meta.dirname, 'page/fonts-build');
const build = '/fonts-build/index.html';
const scene = 'scenes/main.scn';
const fonts = ['fonts/Bangers-Regular.ttf', 'fonts/Exo2-Regular.ttf'];

test.use({
  viewport: { width: 640, height: 400 },
  deviceScaleFactor: 1,
  launchOptions: swiftShaderLaunchOptions,
});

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
  const reference = await readFile(join(captures, 'standard.png'));
  // The CI artifact keeps the output folder of a failed test.
  await writeFile(test.info().outputPath('Standard-browser.png'), frame);
  await writeFile(test.info().outputPath('Standard-desktop.png'), reference);
  const browser = await decodePng(page, frame);
  const desktop = await decodePng(page, reference);
  expect([browser.width, browser.height]).toEqual([640, 400]);
  expect([desktop.width, desktop.height]).toEqual([640, 400]);
  // Four lines of text, so a picture with no text does not match by chance.
  expect(inkShare(desktop)).toBeGreaterThan(0.01);
  expect(differentShare(browser, desktop)).toBeLessThan(0.005);
});

/**
 * Points in four letters of the Bangers title, in the outline of Night 1 and in the letters of
 * Score 1200.
 */
const letterPoints: readonly Point[] = [
  [0.3187, 0.14],
  [0.4531, 0.14],
  [0.5625, 0.14],
  [0.6937, 0.14],
  [0.4469, 0.62],
  [0.475, 0.62],
  [0.3438, 0.715],
  [0.5344, 0.715],
  [0.4281, 0.7375],
];
const backgroundPoint: Point = [0.5, 0.9];

/** Compares the canvas of the loader page with the desktop capture at the letter points. */
const expectLetters = async (page: Page, capture: string, level: string): Promise<void> => {
  const { browser, desktop } = await captureWithDesktop(page, join(captures, capture), level);
  const sum = (u: number, v: number): number =>
    sample(desktop, u, v).reduce((total, channel) => total + channel);
  // A point on the background of the capture would also match a picture without the fonts.
  for (const [u, v] of letterPoints) {
    expect(sum(u, v) - sum(...backgroundPoint), `${u},${v}`).toBeGreaterThan(300);
  }
  // The loader focuses the canvas and outlines its edge, so the points stay inside.
  expectDesktopPoints(browser, desktop, letterPoints, 'the letter');
  expectDesktopPoints(browser, desktop, [backgroundPoint], 'the background');
};

test('the loader page fetches the font files of phi.toml and draws the title with them', async ({
  page,
}) => {
  await page.goto(`${build}?play&level=standard`);
  await expectLetters(page, 'standard.png', 'Standard-loader');
  expect(await hasContext(page, 'webgl2')).toBe(true);
});

test('Full WebGPU draws the project fonts, outlines and bloom of the desktop capture', async ({
  page,
}) => {
  test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
  await playFull(page, build);
  await expectLetters(page, 'full.png', 'Full-loader');
  expect(await hasContext(page, 'webgpu')).toBe(true);
});

test('a font file that the host does not give stops the game with missing-file', async ({
  page,
  pageErrors,
}) => {
  // The second font of phi.toml, so the error names the file that the host did not give.
  await page.route('**/fonts-build/game/fonts/Exo2-Regular.ttf', (route) =>
    route.fulfill({ status: 404 }),
  );
  await page.goto(`${build}?play&level=standard`);
  await expect(page.locator('#error')).toBeVisible({ timeout: 30_000 });
  await expect(page.locator('#error-title')).toHaveText('A game file is missing');
  await expect(page.locator('#error-message')).toContainText('fonts/Exo2-Regular.ttf');
  // The browser writes each failed download to the console.
  expect(pageErrors).toEqual([expect.stringContaining('404')]);
  pageErrors.splice(0);
});
