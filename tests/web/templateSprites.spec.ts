import { expect, test } from './fixtures';
import { decodePng, type Pixels } from './pngPixels';

const IMAGE = 'assets/images/player.png';

function warmPixels({ data, width, height }: Pixels): number {
  const left = Math.floor(width / 2) - 40;
  const top = Math.floor(height / 2) - 40;
  let count = 0;
  for (let y = top; y < top + 80; y += 1) {
    for (let x = left; x < left + 80; x += 1) {
      const offset = (y * width + x) * 4;
      const [r, g, b] = data.subarray(offset, offset + 3);
      if (r > 120 && r > b + 40 && g > b + 10) count += 1;
    }
  }
  return count;
}

for (const level of ['standard', 'basic']) {
  test(`the 2D template draws and animates its sprite sheet on ${level}`, async ({ page }) => {
    await page.setViewportSize({ width: 960, height: 540 });
    await page.addInitScript((path) => {
      const globals = globalThis as unknown as { regions: number[] };
      globals.regions = [];
      let step: ((payload: string) => string) | undefined;
      Object.defineProperty(globalThis, '__phiStep', {
        configurable: true,
        get: () => step,
        set: (bundleStep: (payload: string) => string) => {
          step = (payload) => {
            const response = bundleStep(payload);
            const commands = JSON.parse(response) as {
              sprite2d?: { image?: string; region?: { x: number } | null };
            }[];
            for (const command of commands) {
              const sprite = command.sprite2d;
              if (sprite?.image === path && sprite.region) globals.regions.push(sprite.region.x);
            }
            return response;
          };
        },
      });
    }, IMAGE);

    const asset = page.waitForResponse(
      (response) => response.url().endsWith(IMAGE) && response.ok(),
    );
    await page.goto(`/template-2d/index.html?play&level=${level}`);
    await asset;
    const canvas = page.locator('canvas');
    await expect(canvas).toBeFocused({ timeout: 30_000 });
    await expect
      .poll(async () => warmPixels(await decodePng(page, await canvas.screenshot())), {
        timeout: 30_000,
      })
      .toBeGreaterThan(8);
    await canvas.screenshot({ path: test.info().outputPath('template-2d.png') });

    await page.keyboard.down('KeyD');
    try {
      await expect
        .poll(
          () =>
            page.evaluate(() =>
              [...new Set((globalThis as unknown as { regions: number[] }).regions)].sort(
                (a, b) => a - b,
              ),
            ),
          { timeout: 10_000 },
        )
        .toEqual([0, 16, 32, 48]);
    } finally {
      await page.keyboard.up('KeyD');
    }
    await expect(page.getByRole('alert')).toBeHidden();
  });
}
