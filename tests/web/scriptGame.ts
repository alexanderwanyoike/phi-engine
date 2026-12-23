import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import type { Page } from '@playwright/test';
import { openTestPage } from './fixtures';
import type { GameFiles } from './testPage';

/** A game with this name and one entity that has the script `component`. */
export const scriptGame = (name: string, component: string, props: object): GameFiles => ({
  manifest: `[project]\nname = "${name}"\n`,
  prefabs: {},
  assets: [],
  scenes: {
    'scenes/main.scn': JSON.stringify({
      version: 8,
      entities: [
        {
          name: 'Script',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [{ component, props }],
        },
      ],
    }),
  },
});

/** Gives each later game the scripts of this entry file, whose path starts at this folder. */
export async function serveScripts(page: Page, entry: string): Promise<void> {
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    join(import.meta.dirname, entry),
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
}

/**
 * Loads the page, runs two frames of a game and gives the report of its script. The page asks
 * for the log level `log`, if it is set.
 */
export async function playGame(
  page: Page,
  files: GameFiles,
  label: string,
  log?: string,
): Promise<unknown> {
  await openTestPage(page, { hooks: true, log });
  const names = await page.evaluate(async (gameToStart) => {
    const game = await window.phi.startStepped(window.phi.canvas, gameToStart, {
      onError: (error) => {
        throw error;
      },
    });
    await game.stepFixed({});
    await game.stepFixed({});
    return Object.keys((await game.state()).positions);
  }, files);
  const report = names.find((name) => name.startsWith(label));
  if (report === undefined) throw new Error(`The script reported nothing: ${names.join()}`);
  return JSON.parse(report.slice(label.length));
}
