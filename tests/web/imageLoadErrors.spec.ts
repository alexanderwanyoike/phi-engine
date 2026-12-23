import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { serveScripts } from './scriptGame';
import type { GameFiles } from './testPage';

const folder = '../../crates/phi_engine/tests/fixtures/image_load_errors';
const fixture = join(import.meta.dirname, folder);
/** The web build of the shader fixture, whose compiled sky shader the material uses. */
const shaderBuild = join(import.meta.dirname, 'page/shader-build/game');
const fixtureAssets = ['assets/effects/sparks.vfx', 'assets/materials/night-sky.mat'];
const shader = 'assets/sky.wesl';
/** The image of the effect and the material, which is not in the asset list of the game. */
const image = 'assets/images/spark.png';
/** The most fixed steps until the effect, the material and its shader arrive and load. */
const MOST_STEPS = 600;
const REPORT = 'errors ';

const read = (path: string): Promise<string> => readFile(join(fixture, path), 'utf8');

/** The compiled files of the sky shader in the web build of the shader fixture. */
const compiledShader = async (): Promise<string[]> => {
  const list = JSON.parse(await readFile(join(shaderBuild, '../files.json'), 'utf8')) as {
    files: { path: string }[];
  };
  return list.files
    .map(({ path }) => path.replace(/^game\//, ''))
    .filter((path) => path.startsWith(`composed/${shader}.`));
};

/** Steps the fixture game until its script reports the missing image, and gives that report. */
const lastReport = async (page: Page): Promise<unknown> => {
  const compiled = await compiledShader();
  const files: GameFiles = {
    manifest: await read('phi.toml'),
    scenes: { 'scenes/main.scn': await read('scenes/main.scn') },
    prefabs: {},
    assets: [...fixtureAssets, shader, ...compiled],
  };
  await Promise.all([
    ...fixtureAssets.map((path) =>
      page.route(`**/game/${path}`, (route) => route.fulfill({ path: join(fixture, path) })),
    ),
    ...compiled.map((path) =>
      page.route(`**/game/${path}`, (route) => route.fulfill({ path: join(shaderBuild, path) })),
    ),
  ]);
  const report = await page.evaluate(
    async ({ gameFiles, mostSteps, label }) => {
      const game = await window.phi.startStepped(window.phi.canvas, gameFiles, {
        onError: (error) => {
          throw error;
        },
      });
      const failed = (name: string): boolean => {
        if (!name.startsWith(label)) return false;
        const { particles, material } = JSON.parse(name.slice(label.length)) as {
          particles: string | null;
          material: { state: string };
        };
        return particles !== null && material.state === 'failed';
      };
      // The files arrive between two steps, so the wait for an animation frame lets the browser
      // deliver them, as the frame loop of a game does.
      const stepUntilFailed = async (steps: number): Promise<string | undefined> => {
        const name = Object.keys((await game.state()).positions).find(failed);
        if (steps >= mostSteps || name !== undefined) return name;
        await new Promise(requestAnimationFrame);
        await game.stepFixed({});
        return stepUntilFailed(steps + 1);
      };
      const name = await stepUntilFailed(0);
      game.stop();
      return name;
    },
    { gameFiles: files, mostSteps: MOST_STEPS, label: REPORT },
  );
  if (report === undefined) throw new Error('The script did not report the missing image.');
  return JSON.parse(report.slice(REPORT.length));
};

for (const backend of ['standard', 'basic'] as const) {
  test(`a script sees the missing image of an effect and a material on ${backend}`, async ({
    page,
    pageErrors,
  }) => {
    await serveScripts(page, join(folder, 'scripts/index.ts'));
    await openTestPage(page, { hooks: true, backend });

    const report = await lastReport(page);

    // The desktop test of the fixture expects the same report.
    expect(report).toEqual(JSON.parse(await read('failed-report.json')));
    expect(pageErrors).toEqual([
      expect.stringContaining(`path=${image} error=${image}: the file is not in the project`),
    ]);
    pageErrors.splice(0);
  });
}
