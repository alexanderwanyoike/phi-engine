import type { ConsoleMessage, Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { playGame, scriptGame, serveScripts } from './scriptGame';

const SETTINGS_FIXTURE = '../../crates/phi_engine/tests/fixtures/player_settings/scripts/index.ts';
const SAVES_FIXTURE = '../../crates/phi_engine/tests/fixtures/script_saves/scripts/index.ts';

/** A line of the engine starts with the target of its event, for example `phi_storage::storage: `. */
const ENGINE_LINE = /^[a-z_][a-z0-9_]*(::[a-z0-9_]+)*: /;

interface ConsoleLine {
  type: string;
  text: string;
}

/** Collects each console line of the page from now on. */
const consoleLines = (page: Page): ConsoleLine[] => {
  const lines: ConsoleLine[] = [];
  page.on('console', (message: ConsoleMessage) =>
    lines.push({ type: message.type(), text: message.text() }),
  );
  return lines;
};

/** Opens the test page and puts the text in the storage, before a game starts. */
const store = async (page: Page, key: string, text: string): Promise<void> => {
  await openTestPage(page, { hooks: true });
  await page.evaluate(([name, value]) => localStorage.setItem(name, value), [key, text]);
};

test('damaged settings give one console warning with the reason', async ({ page }) => {
  await serveScripts(page, SETTINGS_FIXTURE);
  await store(page, 'phi/Game A/settings', '[ui\ntext_scale = 2');
  const lines = consoleLines(page);

  await playGame(page, scriptGame('Game A', 'ReadTextScale', {}), 'text scale ');

  const warnings = lines.filter(({ text }) => text.includes('settings are damaged'));
  expect(warnings).toHaveLength(1);
  expect(warnings[0].type).toBe('warning');
  expect(warnings[0].text).toContain('reason=');
});

test('a damaged save gives one console warning with the reason, also after a save over it', async ({
  page,
}) => {
  await serveScripts(page, SAVES_FIXTURE);
  await store(
    page,
    'phi/Script saves/saves/progress/main',
    '{ "phi_save": 1, "version": 1, "data": ',
  );
  const lines = consoleLines(page);

  await playGame(page, scriptGame('Script saves', 'WatchState', { level: 3 }), 'states 2 ');

  const warnings = lines.filter(({ text }) => text.includes('save is damaged'));
  expect(warnings).toHaveLength(1);
  expect(warnings[0].type).toBe('warning');
  expect(warnings[0].text).toContain('error=');
});

test('a normal game writes no engine line to the console', async ({ page }) => {
  const lines = consoleLines(page);
  await openTestPage(page, { hooks: true });

  await page.evaluate(async () => {
    const game = await window.phi.steppedLampwarden();
    const step = async (left: number): Promise<void> => {
      if (left === 0) return;
      await game.stepFixed({});
      await step(left - 1);
    };
    try {
      await step(30);
    } finally {
      game.stop();
    }
  });

  // The software renderer of the browser also writes GL driver messages.
  expect(lines.filter(({ text }) => ENGINE_LINE.test(text))).toEqual([]);
});

for (const { name, log, infoLines } of [
  { name: 'a page with no log level hides', log: undefined, infoLines: 0 },
  { name: 'a page with ?log=info shows', log: 'info', infoLines: 1 },
]) {
  test(`${name} the info line of good settings`, async ({ page }) => {
    await serveScripts(page, SETTINGS_FIXTURE);
    await store(page, 'phi/Game A/settings', '[ui]\ntext_scale = 1.5\n');
    const lines = consoleLines(page);

    await playGame(page, scriptGame('Game A', 'ReadTextScale', {}), 'text scale ', log);

    const used = lines.filter(({ text }) => text.includes('uses the saved settings'));
    expect(used).toHaveLength(infoLines);
    for (const { type } of used) expect(type).toBe('info');
  });
}

test('an unknown log level gives one warning with the levels, and hides the info lines', async ({
  page,
}) => {
  await serveScripts(page, SETTINGS_FIXTURE);
  await store(page, 'phi/Game A/settings', '[ui]\ntext_scale = 1.5\n');
  const lines = consoleLines(page);

  await playGame(page, scriptGame('Game A', 'ReadTextScale', {}), 'text scale ', 'loud');

  const engineLines = lines.filter(({ text }) => ENGINE_LINE.test(text));
  expect(engineLines.map(({ type }) => type)).toEqual(['warning']);
  expect(engineLines[0].text).toContain('"loud"');
  expect(engineLines[0].text).toContain('warn, info, debug and trace');
});
