import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import type { ReplayInput } from './replayRecording';
import { scriptGame, serveScripts } from './scriptGame';
import { installTestGamepad, type TestGamepad } from './testGamepad';
import type { HookedGame } from './testPage';

declare global {
  interface Window {
    fullscreenGame: HookedGame;
    answerFullscreen: () => void;
  }
}

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_display/scripts/index.ts';

interface DisplayState {
  change: { state: string; reason?: string; secondsLeft?: number };
  windowMode: string;
}

/** The last report of the script, from the names of the entities. */
function lastDisplay(names: string[]): DisplayState {
  const reports = names.flatMap((name) => {
    const [, frame, state] = /^display (\d+) (.*)$/.exec(name) ?? [];
    return state === undefined ? [] : [{ frame: Number(frame), state }];
  });
  reports.sort((a, b) => a.frame - b.frame);
  const last = reports.at(-1);
  if (last === undefined) throw new Error(`The script reported nothing: ${names.join()}`);
  return JSON.parse(last.state) as DisplayState;
}

/** Runs one frame, and gives the display that its script sees. */
async function step(page: Page, input: ReplayInput = {}): Promise<DisplayState> {
  const names = await page.evaluate(async (stepInput) => {
    await window.fullscreenGame.stepFixed(stepInput);
    return Object.keys((await window.fullscreenGame.state()).positions);
  }, input);
  return lastDisplay(names);
}

/**
 * Runs some frames with no action of the player that the browser sees. The test gamepad can press
 * its south button in them.
 *
 * Playwright gives the page a user activation with each evaluation, as a click does. So this
 * waits in the page until the activation is over, and one evaluation does everything.
 */
async function stepWithNoPlayer(
  page: Page,
  { pressesGamepad = false }: { pressesGamepad?: boolean } = {},
): Promise<DisplayState & { fullscreen: boolean }> {
  const { names, fullscreen } = await page.evaluate(async (presses) => {
    const nextFrame = () => new Promise(requestAnimationFrame);
    await new Promise<void>((resolve) => {
      const timer = setInterval(() => {
        if (navigator.userActivation.isActive) return;
        clearInterval(timer);
        resolve();
      }, 50);
    });
    const game = window.fullscreenGame;
    await game.stepFixed({});
    if (presses) {
      const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
      testGamepad.buttons[0] = { pressed: true, value: 1 };
      await game.stepFixed({});
      testGamepad.buttons[0] = { pressed: false, value: 0 };
    }
    await game.stepFixed({});
    await nextFrame();
    await game.stepFixed({});
    return {
      names: Object.keys((await game.state()).positions),
      fullscreen: document.fullscreenElement !== null,
    };
  }, pressesGamepad);
  return { ...lastDisplay(names), fullscreen };
}

/** Starts the game of the fixture. */
async function startGame(page: Page, props: object = {}): Promise<void> {
  await openTestPage(page, { hooks: true });
  await page.evaluate(
    async (files) => {
      window.fullscreenGame = await window.phi.steppedGame(files);
    },
    scriptGame('Fullscreen', 'FullscreenGame', props),
  );
}

const fullscreenElement = async (page: Page): Promise<string | undefined> =>
  page.evaluate(() => document.fullscreenElement?.id);

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

const WAITING = { change: { state: 'waiting' }, windowMode: 'fullscreen' };
const WAITING_IN_THE_PAGE = {
  change: { state: 'waiting' },
  windowMode: 'windowed',
  fullscreen: false,
};

/** Clicks the button of the game, and lets the game run a frame after each part of the click. */
async function clickButton(page: Page): Promise<void> {
  const { width, height } = (await page.locator('canvas').boundingBox()) ?? { width: 0, height: 0 };
  await page.mouse.move(width / 2, height / 2);
  await step(page);
  await page.mouse.down();
  await step(page);
  await page.mouse.up();
  await step(page);
}

test('a click on a button of the game puts the canvas in fullscreen', async ({ page }) => {
  await startGame(page);

  await clickButton(page);

  await expect.poll(() => fullscreenElement(page)).toBe('game');
  await expect.poll(() => step(page)).toMatchObject(WAITING);
});

for (const { name, press } of [
  { name: 'click', press: (page: Page) => page.mouse.click(5, 5) },
  { name: 'key press', press: (page: Page) => page.keyboard.press('KeyK') },
]) {
  test(`a request with no click starts at the next ${name}`, async ({ page }) => {
    await startGame(page, { asksAtStart: true });
    await page.locator('canvas').focus();
    expect(await stepWithNoPlayer(page)).toMatchObject(WAITING_IN_THE_PAGE);

    await press(page);

    await expect.poll(() => fullscreenElement(page)).toBe('game');
    await expect.poll(() => step(page)).toMatchObject(WAITING);
  });
}

test('a gamepad press on the button does not count for the browser', async ({ page }) => {
  await installTestGamepad(page);
  await startGame(page);
  await page.locator('canvas').focus();
  await step(page);
  // The first press of a direction gives the button its focus.
  await step(page, { actions: { ui_down: true } });

  const pressed = await stepWithNoPlayer(page, { pressesGamepad: true });

  expect(pressed).toMatchObject(WAITING_IN_THE_PAGE);
  await page.mouse.click(5, 5);
  await expect.poll(() => fullscreenElement(page)).toBe('game');
});

test('the end of the time leaves fullscreen', async ({ page }) => {
  await startGame(page, { confirmSeconds: 5 });
  await clickButton(page);
  await expect.poll(() => fullscreenElement(page)).toBe('game');

  const end = { change: { state: 'reverted', reason: 'timeout' }, windowMode: 'windowed' };
  await expect.poll(() => step(page), { timeout: 15_000 }).toMatchObject(end);
  await expect.poll(() => fullscreenElement(page)).toBeUndefined();
});

test('a player who leaves fullscreen in the wait reverts the change', async ({ page }) => {
  await startGame(page);
  await clickButton(page);
  await expect.poll(() => step(page)).toMatchObject(WAITING);

  // Escape is a key of the browser, and a test can press only the keys of the page.
  await page.evaluate(() => document.exitFullscreen());

  const end = { change: { state: 'reverted', reason: 'player' }, windowMode: 'windowed' };
  await expect.poll(() => step(page)).toMatchObject(end);
});

test('a refused request reverts the change', async ({ page }) => {
  await page.addInitScript(() => {
    HTMLElement.prototype.requestFullscreen = () => Promise.reject(new TypeError('Refused.'));
  });
  await startGame(page);

  await clickButton(page);

  const end = { change: { state: 'reverted', reason: 'refused' }, windowMode: 'windowed' };
  await expect.poll(() => step(page)).toMatchObject(end);
});

test('a change that the game takes back before the browser answers leaves fullscreen', async ({
  page,
}) => {
  await startGame(page);
  await page.evaluate(() => {
    const { canvas } = window.phi;
    const request = canvas.requestFullscreen.bind(canvas);
    canvas.requestFullscreen = async (options) => {
      await new Promise<void>((resolve) => {
        window.answerFullscreen = resolve;
      });
      return request(options);
    };
    document.addEventListener('fullscreenchange', () => {
      document.title += document.fullscreenElement ? ' in' : ' out';
    });
  });
  await clickButton(page);
  const taken = await step(page, { actions: { ui_up: true } });
  expect(taken.change).toEqual({ state: 'reverted', reason: 'player' });
  await page.evaluate(() => window.answerFullscreen());

  await expect.poll(() => page.title()).toMatch(/ in out$/);
  expect(await step(page)).toEqual({ change: taken.change, windowMode: 'windowed' });
});

test('a page that cannot leave fullscreen still shows its real window mode', async ({ page }) => {
  await startGame(page);
  await clickButton(page);
  await expect.poll(() => step(page)).toMatchObject(WAITING);
  await page.evaluate(() => {
    document.exitFullscreen = () => Promise.reject(new TypeError('Refused.'));
  });

  await step(page, { actions: { ui_up: true } });

  const end = { change: { state: 'reverted', reason: 'player' }, windowMode: 'fullscreen' };
  await expect.poll(() => step(page)).toEqual(end);
});

test('saved fullscreen starts at the first click after a reload', async ({ page }) => {
  await startGame(page);
  await clickButton(page);
  await expect.poll(() => step(page)).toMatchObject(WAITING);
  await step(page, { actions: { ui_back: true } });

  await startGame(page);
  expect(await stepWithNoPlayer(page)).toEqual({
    change: { state: 'none' },
    windowMode: 'windowed',
    fullscreen: false,
  });
  await page.mouse.click(5, 5);

  await expect.poll(() => fullscreenElement(page)).toBe('game');
  await expect
    .poll(() => step(page))
    .toEqual({ change: { state: 'none' }, windowMode: 'fullscreen' });
});

test('the end of the game leaves fullscreen', async ({ page }) => {
  await startGame(page);
  await clickButton(page);
  await expect.poll(() => fullscreenElement(page)).toBe('game');

  await page.evaluate(() => window.fullscreenGame.stop());

  await expect.poll(() => fullscreenElement(page)).toBeUndefined();
});
