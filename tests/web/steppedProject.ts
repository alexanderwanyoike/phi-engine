import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import { openTestPage } from './fixtures';
import type { GameState, ReplayInput } from './replayRecording';

/**
 * Plays a project folder with a stepped game, one fixed update for each input, and gives the
 * state after each update.
 */
export async function playProject(
  page: Page,
  basic: boolean,
  folder: string,
  inputs: readonly ReplayInput[],
): Promise<GameState[]> {
  const manifestText = await readFile(join(folder, 'phi.toml'), 'utf8');
  const sceneText = await readFile(join(folder, 'scenes/main.scn'), 'utf8');
  const scripts = execFileSync(
    'bun',
    ['build', join(folder, 'scripts/index.ts'), '--format=iife', '--target=browser'],
    { encoding: 'utf8' },
  );
  await openTestPage(page, { hooks: true, backend: basic ? 'basic' : 'standard' });
  await page.addScriptTag({ content: scripts });
  return page.evaluate(
    async ({ manifest, scene, steps }) => {
      const game = await window.phi.steppedGame({
        manifest,
        scenes: { 'scenes/main.scn': scene },
        prefabs: {},
        assets: [],
      });
      try {
        const states: GameState[] = [];
        await steps.reduce(async (before, input) => {
          await before;
          await game.stepFixed(input);
          states.push(await game.state());
        }, Promise.resolve());
        return states;
      } finally {
        game.stop();
      }
    },
    { manifest: manifestText, scene: sceneText, steps: inputs },
  );
}

/** The desktop states as the page gives them. The page adds its audio state with no sound. */
export const withSilentAudio = (states: readonly GameState[]) =>
  states.map((state) => ({
    ...state,
    audio: {
      hardware_available: false,
      total_played: 0,
      last_sound: null,
      last_sound_seconds: null,
    },
  }));
