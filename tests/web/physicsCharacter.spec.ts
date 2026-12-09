import { execFileSync } from 'node:child_process';
import type { Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { expect, openTestPage, test } from './fixtures';

const fixture = join(
  import.meta.dirname,
  '../../crates/phi_engine/tests/fixtures/physics_character',
);

async function runCharacter(page: Page, basic: boolean, component: string, secondStep = false) {
  const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
  const sceneText = (await readFile(join(fixture, 'scenes/main.scn'), 'utf8')).replace(
    'CharacterProbe',
    component,
  );
  const scripts = execFileSync(
    'bun',
    ['build', join(fixture, 'scripts/index.ts'), '--format=iife', '--target=browser'],
    { encoding: 'utf8' },
  );
  await openTestPage(page, { hooks: true, basic });
  await page.addScriptTag({ content: scripts });
  return page.evaluate(
    async ({ manifest, scene, second }) => {
      const game = await window.phi.steppedGame({
        manifest,
        scenes: { 'scenes/main.scn': scene },
      });
      try {
        await game.stepFixed({});
        if (second) await game.stepFixed({});
        return await game.state();
      } finally {
        game.stop();
      }
    },
    { manifest: manifestText, scene: sceneText, second: secondStep },
  );
}

for (const basic of [false, true]) {
  const level = basic ? 'Basic' : 'Standard';
  test(`character movement on ${level}`, async ({ page }) => {
    const state = await runCharacter(page, basic, 'CharacterProbe');
    expect(state.positions.Results[0]).toBeCloseTo(0.51, 1);
    expect(state.positions.Results[1]).toBeCloseTo(1.99, 1);
    expect(state.positions.Results[2]).toBeCloseTo(2.49, 1);
    expect(state.positions.Player[0]).toBeCloseTo(-2, 1);
    expect(state.positions.Player[1]).toBeCloseTo(2.49, 1);
  });
  test(`stationary character floor contact on ${level}`, async ({ page }) => {
    const idle = await runCharacter(page, basic, 'IdleCharacterProbe');
    expect(idle.positions.Results[0]).toBeCloseTo(0.51, 1);
    const corner = await runCharacter(page, basic, 'CornerProbe');
    expect(corner.positions.Results[0]).toBe(1);
  });
  test(`new character joins physics on ${level}`, async ({ page }) => {
    const state = await runCharacter(page, basic, 'NewCharacterProbe', true);
    expect(state.positions['New character'][1]).toBeCloseTo(0.51, 1);
  });
  test(`character phases and setting ranges on ${level}`, async ({ page }) => {
    const phases = await runCharacter(page, basic, 'CharacterPhaseProbe');
    expect(phases.positions.Results).toEqual([1, 1, 0]);
    const settings = await runCharacter(page, basic, 'CharacterSettingsProbe');
    expect(settings.positions.Results[0]).toBe(2);
  });
}
