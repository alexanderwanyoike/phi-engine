import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { blockStorage, storedValues } from './pageStorage';
import { playGame, scriptGame, serveScripts } from './scriptGame';
import type { GameFiles } from './testPage';

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_saves/scripts/index.ts';

/** What the script `WatchState` reports after its second frame. */
interface Report {
  states: { state: string; reason?: string }[];
  data: { level: number };
  slots: string[];
}

const gameFiles = (component: string, props: object): GameFiles =>
  scriptGame('Script saves', component, props);

/** The game saves the level in its first frame, or saves nothing if the level is 0. */
const playTwoFrames = async (page: Page, level: number): Promise<Report> =>
  (await playGame(page, gameFiles('WatchState', { level }), 'states 2 ')) as Report;

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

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
  await blockStorage(page);

  const report = await playTwoFrames(page, 4);

  expect(report.states.map(({ state }) => state)).toEqual(['failed', 'saving', 'failed']);
  for (const { reason } of [report.states[0], report.states[2]]) {
    expect(reason).toContain('the browser blocks the storage of this page');
  }
  expect(report.data.level).toBe(4);
});

test('a script error stops the game in a page, and the saves of that step stay', async ({
  page,
  pageErrors,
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
  expect(pageErrors).toEqual([expect.stringContaining('This step fails.')]);
  pageErrors.splice(0);

  const next = await playTwoFrames(page, 0);

  expect(next.states[0]).toEqual({ state: 'loaded' });
  expect(next.data.level).toBe(3);
});

test('a script upgrades a save, and a step that fails keeps the save in the page', async ({
  page,
}) => {
  const key = 'phi/Script saves/saves/journey/main';
  const old = JSON.stringify({ phi_save: 1, version: 1, data: { route: '1' } });
  const readJourney = (props: object): Promise<unknown> =>
    playGame(page, gameFiles('ReadJourney', props), 'journey ');
  await openTestPage(page, { hooks: true });
  await page.evaluate(([name, text]) => localStorage.setItem(name, text), [key, old]);

  const defaults = { route: 'start', coins: 5 };
  const recovered = { state: { state: 'recovered' }, data: defaults };
  expect(await readJourney({ faulty: 3 })).toEqual(recovered);
  expect(await storedValues(page)).toMatchObject({ [key]: old });

  const upgraded = { state: { state: 'upgraded' }, data: { route: '1 2 3', coins: 5 } };
  expect(await readJourney({})).toEqual(upgraded);

  expect(await readJourney({ faulty: 3, save: true })).toEqual(recovered);
  expect(await storedValues(page)).toMatchObject({ [`${key}.bad`]: old });
  const saved = { state: { state: 'loaded' }, data: { route: 'saved', coins: 1 } };
  expect(await readJourney({})).toEqual(saved);
});
