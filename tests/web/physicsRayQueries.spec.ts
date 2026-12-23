import { execFileSync } from 'node:child_process';
import type { Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_ray_queries',
);

async function runRay(page: Page, basic: boolean, component: string) {
  const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
  const sceneText = (await readFile(join(fixture, 'scenes/main.scn'), 'utf8')).replace(
    'RayProbe',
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
}
