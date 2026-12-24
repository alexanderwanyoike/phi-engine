import { execFileSync } from 'node:child_process';
import type { Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

const fixtures = join(import.meta.dirname, '../../crates/phi_engine/tests/fixtures');

/** Runs one step of a fixture with `component` in the place of the script `placeholder`. */
async function runQuery(
  page: Page,
  basic: boolean,
  [folder, placeholder]: readonly [string, string],
  component: string,
) {
  const fixture = join(fixtures, folder);
  const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
  const sceneText = (await readFile(join(fixture, 'scenes/main.scn'), 'utf8')).replace(
    placeholder,
    component,
  );
  const scripts = execFileSync(
    'bun',
    ['build', join(fixture, 'scripts/index.ts'), '--format=iife', '--target=browser'],
    { encoding: 'utf8' },
  );
  await openTestPage(page, { hooks: true, backend: basic ? 'basic' : 'standard' });
  await page.addScriptTag({ content: scripts });
  return page.evaluate(
    async ({ manifest, scene }) => {
      const game = await window.phi.steppedGame({
        manifest,
        prefabs: {},
        assets: [],
        scenes: { 'scenes/main.scn': scene },
      });
      try {
        await game.stepFixed({});
        return await game.state();
      } finally {
        game.stop();
      }
    },
    { manifest: manifestText, scene: sceneText },
  );
}

function runRay(page: Page, basic: boolean, component: string) {
  return runQuery(page, basic, ['physics_ray_queries', 'RayProbe'], component);
}

for (const basic of [false, true]) {
  const level = basic ? 'Basic' : 'Standard';
  test(`physics ray queries on ${level}`, async ({ page }) => {
    const state = await runRay(page, basic, 'RayProbe');
    expect(state.positions['Fixed hit']).toEqual([3.5, 3.5, -1]);
    expect(state.positions['Update hit']).toEqual([1.5, 0.5, 3.5]);
    expect(state.positions.Results[0]).toBe(2.5);
  });
  test(`ray option validation on ${level}`, async ({ page }) => {
    const state = await runRay(page, basic, 'RayValidationProbe');
    expect(state.positions.Results).toEqual([13, 1, 3.5]);
  });
  test(`ray identity when destruction throws on ${level}`, async ({ page, pageErrors }) => {
    const state = await runRay(page, basic, 'RayDestroyCallbackProbe');
    expect(state.positions['Fixed hit'][0]).toBe(1.5);
    expect(state.positions['Update hit'][0]).toBe(3.5);
    expect(pageErrors).toEqual([
      expect.stringContaining(
        'scenes/main.scn: onDestroy() in ThrowingDestroyProbe: Error: Expected destroy hook failure.',
      ),
    ]);
    pageErrors.splice(0);
  });
  for (const probe of ['RayProbe', 'CastProbe', 'OverlapProbe', 'BothWorldsProbe']) {
    test(`2D physics ${probe} on ${level}`, async ({ page }) => {
      const state = await runQuery(page, basic, ['physics_queries_2d', 'QueryProbe'], probe);
      // The script makes the checks. It moves this entity after the last one.
      expect(state.positions.Done).toEqual([1, 0, 0]);
    });
  }
}
