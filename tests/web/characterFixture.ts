import { execFileSync } from 'node:child_process';
import type { Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { openTestPage } from './fixtures';

export async function runCharacter(
  page: Page,
  basic: boolean,
  fixture: string,
  initialComponent: string,
  component: string,
  secondStep = false,
) {
  const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
  const sceneText = (await readFile(join(fixture, 'scenes/main.scn'), 'utf8')).replace(
    initialComponent,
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
    async ({ manifest, scene, second }) => {
      const game = await window.phi.steppedGame({
        manifest,
        scenes: { 'scenes/main.scn': scene },
        prefabs: {},
        assets: [],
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
