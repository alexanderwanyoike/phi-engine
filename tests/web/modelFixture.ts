import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, openTestPage } from './fixtures';
import type { Pixels } from './pngPixels';
import type { GameFiles } from './testPage';

export type FixtureLevel = 'standard' | 'basic';

/** A fixture game with one model, its desktop reference pictures and its web build. */
export interface ModelFixture {
  build: string;
  folder: string;
  asset: string;
  scene: string;
}

/** Counts the pixels where a color channel differs by more than `tolerance`. */
export const differingPixels = (a: Pixels, b: Pixels, tolerance: number): number => {
  expect([a.width, a.height]).toEqual([b.width, b.height]);
  let count = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    if (
      Math.abs(a.data[i] - b.data[i]) > tolerance ||
      Math.abs(a.data[i + 1] - b.data[i + 1]) > tolerance ||
      Math.abs(a.data[i + 2] - b.data[i + 2]) > tolerance
    ) {
      count += 1;
    }
  }
  return count;
};

/**
 * Opens the test page on the render level and serves the built model and scripts. Gives the
 * game files of the build and the desktop reference picture of the level.
 */
export const openModelFixture = async (
  page: Page,
  { build, folder, asset, scene }: ModelFixture,
  level: FixtureLevel,
): Promise<{ files: GameFiles; reference: Buffer }> => {
  const levels: unknown = JSON.parse(await readFile(join(folder, 'reference-levels.json'), 'utf8'));
  expect(levels).toEqual({ standard: 'standard', basic: 'basic' });
  const reference = await readFile(join(folder, `reference-${level}.png`));
  const model = await readFile(join(build, 'game', asset));
  expect(model.equals(await readFile(join(folder, asset)))).toBe(true);
  const files: GameFiles = {
    manifest: await readFile(join(build, 'game/phi.toml'), 'utf8'),
    assets: [asset],
    scenes: { [scene]: await readFile(join(build, 'game', scene), 'utf8') },
    prefabs: {},
  };
  await page.route(`**/game/${asset}`, (route) =>
    route.fulfill({ body: model, contentType: 'model/gltf-binary' }),
  );
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ path: join(build, 'game/scripts.js'), contentType: 'text/javascript' }),
  );
  await openTestPage(page, { hooks: true, basic: level === 'basic' });
  return { files, reference };
};
