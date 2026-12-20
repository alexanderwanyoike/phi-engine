import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_shape_queries',
);

for (const basic of [false, true]) {
  test(`physics shape queries on ${basic ? 'Basic' : 'Standard'}`, async ({ page }) => {
    const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
    const sceneText = await readFile(join(fixture, 'scenes/main.scn'), 'utf8');
    const scripts = execFileSync(
      'bun',
      ['build', join(fixture, 'scripts/index.ts'), '--format=iife', '--target=browser'],
      { encoding: 'utf8' },
    );
    await openTestPage(page, { hooks: true, backend: basic ? 'basic' : 'standard' });
    await page.addScriptTag({ content: scripts });
    const state = await page.evaluate(
      async ({ manifest, scene }) => {
        const game = await window.phi.steppedGame({
          manifest,
          scenes: { 'scenes/main.scn': scene },
          prefabs: {},
          assets: [],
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
    expect(state.positions['Cast hit'][0]).toBeCloseTo(3.3, 2);
    expect(state.positions['Cast hit'][1]).toBeCloseTo(3.5, 2);
    expect(state.positions['Cast hit'][2]).toBeCloseTo(-1, 2);
    expect(state.positions['Overlap hit']).toEqual([2, 3, 1]);
    expect(state.positions.Results[0]).toBe(4);
    expect(state.positions.Results[1]).toBeCloseTo(3.3, 2);
    expect(state.positions.Results[2]).toBe(0);
  });
}
