import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';

const GAME = 'Game A';
const MAIN_KEY = 'phi/Game A/saves/progress/main';
const BAD_KEY = `${MAIN_KEY}.bad`;

/** Saves the JSON text in the main slot, and gives the state of the save. */
const save = async (page: Page, data: string, game = GAME): Promise<string> =>
  page.evaluate(
    ([name, json]) => new window.phi.TestStorage(name).save('main', json),
    [game, data],
  );

/** The JSON text that a new start of the game gets from the main slot, or the state. */
const load = async (page: Page, game = GAME): Promise<string> =>
  page.evaluate((name) => new window.phi.TestStorage(name).load('main'), game);

const values = async (page: Page): Promise<Record<string, string>> =>
  page.evaluate(() => ({ ...localStorage }));

/** Fills `localStorage` until no more character has space. */
const fillStorage = async (page: Page): Promise<void> =>
  page.evaluate(() => {
    let filler = '';
    for (let size = 4 * 1024 * 1024; size >= 1; size /= 2) {
      try {
        localStorage.setItem('filler', filler + 'x'.repeat(size));
        filler += 'x'.repeat(size);
      } catch {
        // This part has no space, so try a smaller one.
      }
    }
    if (filler.length < 1024 * 1024) throw new Error('The storage is not full.');
  });

test('a slot is still there after a reload of the page', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  expect(await load(page)).toBe('new');
  expect(await save(page, '{"level":4}')).toBe('saved');

  await openTestPage(page, { hooks: true });

  expect(await load(page)).toBe('{"level":4}');
  expect(Object.keys(await values(page))).toEqual([MAIN_KEY]);
});

test('a save while the page closes is there at the next start', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  await page.evaluate((game) => {
    const storage = new window.phi.TestStorage(game);
    window.addEventListener('pagehide', () => storage.save('main', '[1]'));
  }, GAME);

  await openTestPage(page, { hooks: true });

  expect(await load(page)).toBe('[1]');
});

test('two games on one origin have different keys', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  await save(page, '[1]', 'Game A');
  await save(page, '[2]', 'Game B');

  expect(await load(page, 'Game A')).toBe('[1]');
  expect(await load(page, 'Game B')).toBe('[2]');
  expect(Object.keys(await values(page)).sort()).toEqual([
    MAIN_KEY,
    'phi/Game B/saves/progress/main',
  ]);
});

test('a save of a different tab stays', async ({ page, context }) => {
  await openTestPage(page, { hooks: true });
  const other = await context.newPage();
  await openTestPage(other, { hooks: true });
  // The first tab starts the game when no tab has a save.
  const first = await page.evaluateHandle((game) => new window.phi.TestStorage(game), GAME);
  await save(other, '[2]');

  const state = await first.evaluate((storage) => storage.save('main', '[1]'));

  expect(state).toContain('this game did not read at its start');
  expect(await load(page)).toBe('[2]');
});

test('a full storage keeps the old save', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  await save(page, '[1]');
  await fillStorage(page);

  const state = await save(page, `"${'x'.repeat(1000)}"`);

  expect(state).toBe('failed: cannot write saves/progress/main.json: no storage space');
  await openTestPage(page, { hooks: true });
  expect(await load(page)).toBe('[1]');
});

test('a damaged save with no space for its copy stays in its key', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const damaged = `{ "phi_save": 1, "version": 1, "data": "${'x'.repeat(1000)}`;
  await page.evaluate(([key, text]) => localStorage.setItem(key, text), [MAIN_KEY, damaged]);
  await fillStorage(page);
  expect(await load(page)).toBe('recovered');

  expect(await save(page, '[1]')).toContain('no storage space');
  expect((await values(page))[MAIN_KEY]).toBe(damaged);

  await page.evaluate(() => localStorage.removeItem('filler'));
  expect(await save(page, '[1]')).toBe('saved');
  expect((await values(page))[BAD_KEY]).toBe(damaged);
  expect(await load(page)).toBe('[1]');
});

test('a save from a newer Phi stays', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const newer = '{ "phi_save": 2 }';
  const state = await page.evaluate(
    ([game, key, text]) => {
      const storage = new window.phi.TestStorage(game);
      storage.save('main', '[1]');
      localStorage.setItem(key, text);
      return storage.save('main', '[2]');
    },
    [GAME, MAIN_KEY, newer],
  );

  expect(state).toBe('newer');
  expect(await load(page)).toBe('newer');
  expect(await values(page)).toEqual({ [MAIN_KEY]: newer });
});

test('a game starts in a page where the browser blocks the storage', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', {
      get: () => {
        throw new DOMException('Access is denied for this document.', 'SecurityError');
      },
    });
  });
  await openTestPage(page, { hooks: true });

  const states = await page.evaluate((game) => {
    const storage = new window.phi.TestStorage(game);
    return [storage.load('main'), storage.save('main', '[1]'), storage.load('main')];
  }, GAME);
  expect(states[0]).toBe('failed: permission denied');
  expect(states[1]).toContain('the browser blocks the storage of this page');
  expect(states[2]).toBe('[1]');

  const scene = await page.evaluate(async () => {
    const game = await window.phi.steppedLampwarden();
    await game.stepFixed({});
    return Object.keys(await game.state()).length;
  });
  expect(scene).toBeGreaterThan(0);
});
