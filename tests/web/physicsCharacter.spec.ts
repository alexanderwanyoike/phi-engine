import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_character',
);

for (const basic of [false, true]) {
  test(`character movement on ${basic ? 'Basic' : 'Standard'}`, async ({ page }) => {
    const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
    const sceneText = await readFile(join(fixture, 'scenes/main.scn'), 'utf8');
    const scripts = execFileSync(
      'bun',
      ['build', join(fixture, 'scripts/index.ts'), '--format=iife', '--target=browser'],
      { encoding: 'utf8' },
    );
    await openTestPage(page, { hooks: true, basic });
    await page.addScriptTag({ content: scripts });
    const state = await page.evaluate(
      async ({ manifest, scene }) => {
        const game = await window.phi.steppedGame({
          manifest,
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
    expect(state.positions.Results[0]).toBeCloseTo(0.51, 1);
    expect(state.positions.Results[1]).toBeCloseTo(1.99, 1);
    expect(state.positions.Results[2]).toBeCloseTo(2.49, 1);
    expect(state.positions.Player[0]).toBeCloseTo(-2, 1);
    expect(state.positions.Player[1]).toBeCloseTo(2.49, 1);
  });
}
