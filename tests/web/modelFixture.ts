import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, openTestPage } from './fixtures';
import type { Pixels } from './pngPixels';
import type { GameState } from './replayRecording';
import type { GameFiles, HookedGame } from './testPage';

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

/** Serves the built model and scripts of a fixture to the page, and gives its game files. */
export const serveModelFixture = async (
  page: Page,
  { build, folder, asset, scene }: ModelFixture,
): Promise<GameFiles> => {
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
  return files;
};

/**
 * Starts a stepped game of the files in the open test page, steps it `steps` fixed steps with no
 * input, and gives the state after each `each`-th step.
 */
export const playSteps = async (
  page: Page,
  files: GameFiles,
  steps: number,
  each: number,
): Promise<GameState[]> =>
  page.evaluate(
    async ({ gameFiles, count, every }) => {
      const game = await window.phi.steppedGame(gameFiles);
      try {
        const states: GameState[] = [];
        await Array.from({ length: count }, (_, index) => index + 1).reduce(
          async (before, step) => {
            await before;
            await game.stepFixed({});
            if (step % every === 0) states.push(await game.state());
          },
          Promise.resolve(),
        );
        return states;
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, count: steps, every: each },
  );

/**
 * Opens the test page on the render level and serves the built model and scripts. Gives the
 * game files of the build and the desktop reference picture of the level.
 */
export const openModelFixture = async (
  page: Page,
  fixture: ModelFixture,
  level: FixtureLevel,
): Promise<{ files: GameFiles; reference: Buffer }> => {
  const levels: unknown = JSON.parse(
    await readFile(join(fixture.folder, 'reference-levels.json'), 'utf8'),
  );
  expect(levels).toEqual({ standard: 'standard', basic: 'basic' });
  const reference = await readFile(join(fixture.folder, `reference-${level}.png`));
  const files = await serveModelFixture(page, fixture);
  await openTestPage(page, { hooks: true, backend: level });
  return { files, reference };
};

type WorldTransforms = Awaited<ReturnType<HookedGame['state']>>['worldTransforms3d'];

/** The pictures and 3D world transforms of a fixture game before and after the player animates. */
export interface AnimateRun {
  still: Buffer;
  moving: Buffer;
  before: WorldTransforms;
  after: WorldTransforms;
}

/**
 * Starts the game in the page, steps it two times, then presses the `animate` action and steps
 * it 15 more times. Checks that the level uses its own canvas backend.
 */
export const runAnimate = async (
  page: Page,
  files: GameFiles,
  level: FixtureLevel,
): Promise<AnimateRun> => {
  const actual = await page.evaluate(
    async ({ gameFiles, basic }) => {
      const { canvas } = window.phi;
      const game = await window.phi.startStepped(canvas, gameFiles, {
        onError: (error) => {
          throw error;
        },
      });
      try {
        await game.stepFixed({});
        await game.stepFixed({});
        const backend = basic
          ? canvas.getContext('2d') !== null
          : canvas.getContext('webgl2') !== null;
        const still = Array.from(await game.capture());
        const first = await game.state();
        await game.stepFixed({ actions: { animate: true } });
        await Array.from({ length: 15 }, () => ({})).reduce<Promise<void>>(async (previous) => {
          await previous;
          await game.stepFixed({});
        }, Promise.resolve());
        const moving = Array.from(await game.capture());
        const last = await game.state();
        return {
          backend,
          still,
          moving,
          before: first.worldTransforms3d,
          after: last.worldTransforms3d,
          duplicates: [first.duplicates, last.duplicates],
        };
      } finally {
        game.stop();
      }
    },
    { gameFiles: files, basic: level === 'basic' },
  );
  expect(actual.backend).toBe(true);
  expect(actual.duplicates).toEqual([undefined, undefined]);
  return {
    still: Buffer.from(actual.still),
    moving: Buffer.from(actual.moving),
    before: actual.before,
    after: actual.after,
  };
};
