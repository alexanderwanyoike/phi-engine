import { readFile, writeFile } from 'node:fs/promises';
import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';
import { captureCanvas, decodePng, sample, type Pixels } from './pngPixels';
import { permitFullProbe } from './swiftShaderWebGpu';

/** Whether the game canvas has a context of the kind. */
export const hasContext = (page: Page, kind: string): Promise<boolean> =>
  page
    .locator('canvas')
    .evaluate(
      (canvas: HTMLCanvasElement, contextKind) => canvas.getContext(contextKind) !== null,
      kind,
    );

/** A point of a picture, with u and v from 0 to 1. */
export type Point = readonly [number, number];

/** Waits for the first frames of the game, then gives its canvas and the desktop capture. */
export const captureWithDesktop = async (
  page: Page,
  reference: string,
  level: string,
): Promise<{ browser: Pixels; desktop: Pixels }> => {
  await expect(page.locator('canvas')).toBeFocused({ timeout: 30_000 });
  // WebGL validation can report an error after the first frame.
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
  await expect(page.locator('#error')).toBeHidden();
  const image = await captureCanvas(page);
  await test.info().attach(level, { body: image, contentType: 'image/png' });
  // The CI artifact keeps the output folder of a failed test, and not the attachments.
  await writeFile(test.info().outputPath(`${level}-browser.png`), image);
  const browser = await decodePng(page, image);
  const desktop = await decodePng(page, await readFile(reference));
  expect([browser.width, browser.height]).toEqual([desktop.width, desktop.height]);
  return { browser, desktop };
};

/** Expects each channel at each point to be within 12 of the desktop capture. */
export const expectDesktopPoints = (
  browser: Pixels,
  desktop: Pixels,
  points: readonly Point[],
  what: string,
): void => {
  for (const [u, v] of points) {
    const expected = sample(desktop, u, v);
    const actual = sample(browser, u, v);
    actual.forEach((value, i) =>
      expect(
        Math.abs(value - expected[i]),
        `${what} ${actual.join(',')} differs from ${expected.join(',')} at ${u},${v}`,
      ).toBeLessThanOrEqual(12),
    );
  }
};

/** Opens a web build on Full, lets the loader take the SwiftShader adapter and starts the game. */
export const playFull = async (page: Page, build: string): Promise<void> => {
  await page.goto(`${build}?level=full`);
  await permitFullProbe(page);
  await page.getByRole('button', { name: 'Play' }).click();
};
