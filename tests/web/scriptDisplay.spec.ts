import { expect, test } from './fixtures';
import { playGame, scriptGame, serveScripts } from './scriptGame';

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_display/scripts/index.ts';
const GAME = 'Display';

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

test('a page offers only a change of the window mode', async ({ page }) => {
  expect(await playGame(page, scriptGame(GAME, 'ReadDisplay', {}), 'display ')).toMatchObject({
    supports: {
      windowModes: ['windowed', 'fullscreen'],
      modes: false,
      sizes: false,
      monitors: false,
      vsync: false,
      frameLimit: false,
    },
    monitors: [],
    windowMonitor: null,
    modes: [],
    change: { state: 'none' },
  });
});

test('a page that does not permit fullscreen refuses each change at the call', async ({ page }) => {
  await page.route(
    (url) => url.pathname === '/',
    async (route) => {
      const response = await route.fetch();
      const headers = { ...response.headers(), 'permissions-policy': 'fullscreen=()' };
      await route.fulfill({ response, headers });
    },
  );
  const patches = [{ windowMode: 'fullscreen' }, { vsync: false }];
  const frames = [patches.map((patch) => ({ call: 'apply', patch }))];

  const report = await playGame(page, scriptGame(GAME, 'CallDisplay', { frames }), 'frame 1 ');

  expect(report).toMatchObject({
    errors: [
      "RangeError: Display.apply cannot use the window mode 'fullscreen' here. Display.supports.windowModes has windowed.",
      'RangeError: Display.apply cannot change vsync here, because Display.supports.vsync is false.',
    ],
    change: { state: 'none' },
  });
});

test('a browser that does not tell about a click offers no fullscreen', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, 'userActivation', { value: undefined });
  });

  const report = await playGame(page, scriptGame(GAME, 'ReadDisplay', {}), 'display ');

  expect(report).toMatchObject({ supports: { windowModes: ['windowed'] } });
});

const APPLY = { call: 'apply', patch: { windowMode: 'windowed' } };

for (const { name, call } of [
  { name: 'an apply of the window', call: APPLY },
  { name: 'a reset of the settings', call: { call: 'reset' } },
]) {
  test(`${name} waits for nothing on a page with borderless in phi.toml`, async ({ page }) => {
    const game = scriptGame(GAME, 'CallDisplay', { frames: [[call]] });
    const manifest = `${game.manifest}[display]\nwindow_mode = "borderless"\n`;

    const report = await playGame(page, { ...game, manifest }, 'frame 2 ');

    expect(report).toMatchObject({
      errors: [],
      current: { windowMode: 'windowed' },
      change: { state: 'none' },
    });
  });
}
