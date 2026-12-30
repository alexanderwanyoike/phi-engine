import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { blockStorage, fillStorage, storedValues } from './pageStorage';
import { playGame, scriptGame, serveScripts } from './scriptGame';

const FIXTURE = '../../crates/phi_engine/tests/fixtures/player_settings/scripts/index.ts';
const GAME = 'Game A';
const KEY = 'phi/Game A/settings';

interface SaveState {
  state: string;
  reason?: string;
}

/** The game sets and saves the text scale in its first frame. Gives the state after the save. */
async function saveTextScale(page: Page, scale: number, game = GAME): Promise<SaveState> {
  const files = scriptGame(game, 'SaveTextScale', { scale });
  const states = (await playGame(page, files, 'states 2 ')) as SaveState[];
  expect(states[0]).toEqual({ state: 'none' });
  return states[2];
}

/** The text scale that a script gets in the first step after a load of the page. */
async function textScale(page: Page, game = GAME): Promise<unknown> {
  const report = await playGame(page, scriptGame(game, 'ReadTextScale', {}), 'text scale ');
  return (report as { settings: number }).settings;
}

/** Puts a value in the storage, before a game starts. */
async function store(page: Page, key: string, text: string): Promise<void> {
  await openTestPage(page, { hooks: true });
  await page.evaluate(([name, value]) => localStorage.setItem(name, value), [key, text]);
}

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

test('the text scale is still there after a reload of the page', async ({ page }) => {
  expect(await saveTextScale(page, 1.5)).toEqual({ state: 'saved' });

  expect(await textScale(page)).toBe(1.5);
  expect(Object.keys(await storedValues(page))).toEqual([KEY]);
});

test('the volumes are still there after a reload of the page', async ({ page }) => {
  const game = (component: string) => {
    const files = scriptGame(GAME, component, {});
    return { ...files, manifest: `${files.manifest}[audio.buses]\nmusic = { volume = 0.8 }\n` };
  };
  const saved = { master: 0.5, music: 0.6, muted: true };
  expect(await playGame(page, game('SaveVolumes'), 'volumes 2 ')).toEqual(saved);

  expect(await playGame(page, game('ReadVolumes'), 'volumes ')).toEqual(saved);
  expect((await storedValues(page))[KEY]).toContain(
    '[audio.buses.music]\nvolume = 0.6\nmuted = true\n',
  );
});

test('the vibration strength is still there after a reload of the page', async ({ page }) => {
  const saved = await playGame(
    page,
    scriptGame(GAME, 'SaveVibration', { strength: 0.6 }),
    'saved vibration 2 ',
  );
  expect(saved).toEqual({ settings: 0.6 });

  const read = await playGame(page, scriptGame(GAME, 'ReadVibration', {}), 'vibration ');
  expect(read).toEqual({ settings: 0.6 });
  expect((await storedValues(page))[KEY]).toContain('[input]\nvibration = 0.6\n');
});

test('two games on one origin have different settings', async ({ page }) => {
  await saveTextScale(page, 1.5, 'Game A');
  await saveTextScale(page, 2, 'Game B');

  expect(await textScale(page, 'Game A')).toBe(1.5);
  expect(await textScale(page, 'Game B')).toBe(2);
  expect(Object.keys(await storedValues(page)).sort()).toEqual([KEY, 'phi/Game B/settings']);
});

for (const { fault, text, copy } of [
  { fault: 'damaged', text: '[ui\ntext_scale = 2', copy: `${KEY}.bad` },
  { fault: 'newer', text: 'version = 99\n[ui]\ntext_scale = 2\n', copy: `${KEY}.newer` },
]) {
  test(`${fault} settings do not stop the game, and the first save keeps them`, async ({
    page,
  }) => {
    await store(page, KEY, text);

    expect(await textScale(page)).toBe(1);
    expect(await storedValues(page)).toEqual({ [KEY]: text });

    expect(await saveTextScale(page, 1.5)).toEqual({ state: 'saved' });
    expect((await storedValues(page))[copy]).toBe(text);
    expect(await textScale(page)).toBe(1.5);
  });
}

test('a page saves no render level, and only the window mode of the display', async ({ page }) => {
  // The engine of this page cannot start with this level.
  await store(page, KEY, '[display]\nvsync = false\n[render]\nlevel = "basic"\n');

  await saveTextScale(page, 1.5);

  const text = (await storedValues(page))[KEY];
  expect(text).toContain('text_scale = 1.5');
  expect(text).toContain('[graphics]');
  expect(text).not.toContain('render');
  expect(text).not.toContain('level');
  expect(text).toContain('[display]\nwindow_mode = "windowed"\n\n');
});

test('a full storage gives the reason and keeps the old settings', async ({ page }) => {
  // This text is shorter than the one of a save, so a save needs more space.
  await store(page, KEY, '[ui]\ntext_scale = 1.5\n');
  await fillStorage(page);

  const state = await saveTextScale(page, 2);

  expect(state.state).toBe('failed');
  expect(state.reason).toContain('no storage space');
  expect(await textScale(page)).toBe(1.5);
});

test('a page where the browser blocks the storage runs the game and gives the reason', async ({
  page,
}) => {
  await blockStorage(page);

  const state = await saveTextScale(page, 1.5);

  expect(state.state).toBe('failed');
  expect(state.reason).toContain('the browser blocks the storage of this page');
  expect(await textScale(page)).toBe(1);
});
