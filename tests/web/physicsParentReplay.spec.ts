import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { GameState } from './replayRecording';
import { expect, openTestPage, test } from './fixtures';

const replays = [
  { folder: 'physics_parent_replay', title: 'a rotating parent gives the exact crate replay' },
  { folder: 'physics_compound_replay', title: 'a compound body gives the exact falling replay' },
];

for (const { folder, title } of replays) {
  const fixture = join(import.meta.dirname, '../../crates/phi_engine/tests/fixtures', folder);
  for (const basic of [false, true]) {
    test(`${title} on ${basic ? 'Basic' : 'Standard'}`, async ({ page }) => {
      const manifestText = await readFile(join(fixture, 'phi.toml'), 'utf8');
      const sceneText = await readFile(join(fixture, 'scenes/main.scn'), 'utf8');
      const expected = (await readFile(join(fixture, 'recording.jsonl'), 'utf8'))
        .trimEnd()
        .split('\n')
        .map((line) => JSON.parse(line) as GameState);
      const scripts = execFileSync(
        'bun',
        ['build', join(fixture, 'scripts/index.ts'), '--format=iife', '--target=browser'],
        { encoding: 'utf8' },
      );
      await openTestPage(page, { hooks: true, backend: basic ? 'basic' : 'standard' });
      await page.addScriptTag({ content: scripts });
      const actual = await page.evaluate(
        async ({ manifest, scene, count }) => {
          const game = await window.phi.steppedGame({
            manifest,
            scenes: { 'scenes/main.scn': scene },
            prefabs: {},
            assets: [],
          });
          try {
            const states: GameState[] = [];
            await Array.from({ length: count }).reduce<Promise<void>>(async (before) => {
              await before;
              await game.stepFixed({});
              states.push(await game.state());
            }, Promise.resolve());
            return states;
          } finally {
            game.stop();
          }
        },
        { manifest: manifestText, scene: sceneText, count: expected.length },
      );
      expect(actual).toEqual(
        expected.map((state) => ({
          ...state,
          audio: {
            hardware_available: false,
            total_played: 0,
            last_sound: null,
            last_sound_seconds: null,
          },
        })),
      );
    });
  }
}
