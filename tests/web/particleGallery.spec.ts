import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';
import { decodePng, type Pixels } from './pngPixels';

type Rgb = [number, number, number];

/** The look of each effect in its quarter of the picture, as in the desktop test. */
const LOOKS: [string, (colour: Rgb) => boolean][] = [
  ['ring sparks', ([r, g, b]) => b > 180 && g > 120 && r < 160],
  ['smoke', ([r, g, b]) => r > 90 && Math.abs(r - g) < 25 && Math.abs(g - b) < 30],
  ['fire', ([r, g, b]) => r > 200 && g > 90 && b < 120],
  ['trail', ([r, g, b]) => r > 150 && b > 150 && g < 150],
];

const MIN_LOOK_PIXELS = 60;

function lookPixels({ data, width, height }: Pixels): number[] {
  const counts = LOOKS.map(() => 0);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const quarter = Math.floor((x * 4) / width);
      const offset = (y * width + x) * 4;
      const [r, g, b] = data.subarray(offset, offset + 3);
      if (LOOKS[quarter][1]([r, g, b])) counts[quarter] += 1;
    }
  }
  return counts;
}

/** Waits until each quarter of the canvas shows its effect, then saves the picture. */
async function expectEffects(page: Page, scene: string): Promise<void> {
  const canvas = page.locator('canvas');
  await expect
    .poll(async () => Math.min(...lookPixels(await decodePng(page, await canvas.screenshot()))), {
      timeout: 30_000,
    })
    .toBeGreaterThanOrEqual(MIN_LOOK_PIXELS);
  await canvas.screenshot({ path: test.info().outputPath(`particle-gallery-${scene}.png`) });
}

test('the particle gallery draws its effects in 3D and 2D on WebGL2', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 540 });
  await page.goto('/particle-gallery/index.html?play&level=standard');
  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  const webgl2 = await canvas.evaluate(
    (element: HTMLCanvasElement) => element.getContext('webgl2') !== null,
  );
  expect(webgl2).toBe(true);

  await expectEffects(page, '3d');
  await page.keyboard.press('Space');
  await expectEffects(page, '2d');
  await expect(page.getByRole('alert')).toBeHidden();
});
