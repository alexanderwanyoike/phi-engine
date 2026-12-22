import { expect, test } from './fixtures';
import { playGame, scriptGame, serveScripts } from './scriptGame';

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_display/scripts/index.ts';
const GAME = 'Display';

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

test('a page offers no change of the display', async ({ page }) => {
  expect(await playGame(page, scriptGame(GAME, 'ReadDisplay', {}), 'display ')).toMatchObject({
    supports: {
      windowModes: ['windowed'],
      modes: false,
      sizes: false,
      monitors: false,
      vsync: false,
      frameLimit: false,
    },
    monitors: [],
    modes: [],
    change: { state: 'none' },
  });
});

test('a page refuses a change of the display at the call', async ({ page }) => {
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
