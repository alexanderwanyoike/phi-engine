import { execFile } from 'node:child_process';
import { join } from 'node:path';
import { promisify } from 'node:util';
import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import type { GameFiles } from './testPage';

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_saves/scripts/index.ts';

/** What the script `WatchState` reports after its second frame. */
interface Report {
  states: { state: string; reason?: string }[];
  data: { level: number };
  slots: string[];
}

/** A game with one entity that has the script `component`. */
const gameFiles = (component: string, props: object): GameFiles => ({
  manifest: '[project]\nname = "Script saves"\n',
  prefabs: {},
  assets: [],
  scenes: {
    'scenes/main.scn': JSON.stringify({
      version: 8,
      entities: [
        {
          name: 'Saves',
          transform2d: { position: [0, 0], rotation: 0, scale: [1, 1], z: 0 },
          scripts: [{ component, props }],
        },
      ],
    }),
  },
});

/** Loads the page, runs two frames of a game and gives the report of its script. */
async function playGame(page: Page, files: GameFiles, label: string): Promise<unknown> {
  await openTestPage(page, { hooks: true });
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

/** The game saves the level in its first frame, or saves nothing if the level is 0. */
const playTwoFrames = async (page: Page, level: number): Promise<Report> =>
  (await playGame(page, gameFiles('WatchState', { level }), 'states 2 ')) as Report;

test.beforeEach(async ({ page }) => {
  const { stdout: bundle } = await promisify(execFile)('bun', [
    'build',
    join(import.meta.dirname, FIXTURE),
    '--target=browser',
    '--format=cjs',
    '--minify',
  ]);
  await page.route('**/build/game/scripts.js', (route) =>
    route.fulfill({ body: bundle, contentType: 'text/javascript' }),
  );
});

test('a script loads the data that it saved before a reload of the page', async ({ page }) => {
  const first = await playTwoFrames(page, 4);
  expect(first.states.map(({ state }) => state)).toEqual(['new', 'saving', 'saved']);

  const second = await playTwoFrames(page, 0);

  expect(second.states.map(({ state }) => state)).toEqual(['loaded', 'loaded']);
  expect(second.data.level).toBe(4);
  expect(second.slots).toEqual(['main']);
});

test('a script saves and loads in a page where the browser blocks the storage', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get: () => {
        throw new DOMException('Access is denied for this document.', 'SecurityError');
      },
    });
  });

  const report = await playTwoFrames(page, 4);

  expect(report.states.map(({ state }) => state)).toEqual(['failed', 'saving', 'failed']);
  for (const { reason } of [report.states[0], report.states[2]]) {
    expect(reason).toContain('the browser blocks the storage of this page');
  }
  expect(report.data.level).toBe(4);
});

test('a script error stops the game in a page, and the saves of that step stay', async ({
  page,
}) => {
  await openTestPage(page, { hooks: true });
  const errors = await page.evaluate(
    async (files) => {
      const texts: string[] = [];
      const game = await window.phi.startStepped(window.phi.canvas, files, {
        onError: (error) => {
          texts.push(String(error));
        },
      });
      await game.stepFixed({});
      try {
        await game.stepFixed({});
      } catch (error) {
        texts.push(String(error));
      }
      return texts;
    },
    gameFiles('FailedStep', {}),
  );
  expect(errors.join()).toContain('This step fails.');

  const next = await playTwoFrames(page, 0);

  expect(next.states[0]).toEqual({ state: 'loaded' });
  expect(next.data.level).toBe(3);
});

test('a script upgrades a save, and a step that fails keeps the save in the page', async ({
  page,
}) => {
  const key = 'phi/Script saves/saves/journey/main';
  const old = JSON.stringify({ phi_save: 1, version: 1, data: { route: '1' } });
  const storedSaves = (): Promise<Record<string, string>> =>
    page.evaluate(() => ({ ...localStorage }));
  const readJourney = (props: object): Promise<unknown> =>
    playGame(page, gameFiles('ReadJourney', props), 'journey ');
  await openTestPage(page, { hooks: true });
  await page.evaluate(([name, text]) => localStorage.setItem(name, text), [key, old]);

  const defaults = { route: 'start', coins: 5 };
  const recovered = { state: { state: 'recovered' }, data: defaults };
  expect(await readJourney({ faulty: 3 })).toEqual(recovered);
  expect(await storedSaves()).toMatchObject({ [key]: old });

  const upgraded = { state: { state: 'upgraded' }, data: { route: '1 2 3', coins: 5 } };
  expect(await readJourney({})).toEqual(upgraded);

  expect(await readJourney({ faulty: 3, save: true })).toEqual(recovered);
  expect(await storedSaves()).toMatchObject({ [`${key}.bad`]: old });
  const saved = { state: { state: 'loaded' }, data: { route: 'saved', coins: 1 } };
  expect(await readJourney({})).toEqual(saved);
});
