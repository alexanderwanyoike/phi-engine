import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import type { ReplayInput } from './replayRecording';
import { scriptGame, serveScripts } from './scriptGame';
import type { HookedGame } from './testPage';

declare global {
  interface Window {
    fullscreenGame: HookedGame;
  }
}

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_display/scripts/index.ts';

interface DisplayState {
  change: { state: string; reason?: string; secondsLeft?: number };
  windowMode: string;
}

/** Runs one frame, and gives the display that its script sees. */
async function step(page: Page, input: ReplayInput = {}): Promise<DisplayState> {
  const names = await page.evaluate(async (stepInput) => {
    await window.fullscreenGame.stepFixed(stepInput);
    return Object.keys((await window.fullscreenGame.state()).positions);
  }, input);
  const reports = names.flatMap((name) => {
    const [, frame, state] = /^display (\d+) (.*)$/.exec(name) ?? [];
    return state === undefined ? [] : [{ frame: Number(frame), state }];
  });
  reports.sort((a, b) => a.frame - b.frame);
  const last = reports.at(-1);
  if (last === undefined) throw new Error(`The script reported nothing: ${names.join()}`);
  return JSON.parse(last.state) as DisplayState;
}

/** Starts the game of the fixture and runs its first frame. */
async function startGame(page: Page, props: object = {}): Promise<void> {
  await openTestPage(page, { hooks: true });
  await page.evaluate(
    async (files) => {
      window.fullscreenGame = await window.phi.steppedGame(files);
    },
    scriptGame('Fullscreen', 'FullscreenGame', props),
  );
  await step(page);
}

const fullscreenElement = async (page: Page): Promise<string | undefined> =>
  page.evaluate(() => document.fullscreenElement?.id);

test.beforeEach(async ({ page }) => serveScripts(page, FIXTURE));

test('a click on a button of the game puts the canvas in fullscreen', async ({ page }) => {
  await startGame(page);
  const { width, height } = (await page.locator('canvas').boundingBox()) ?? { width: 0, height: 0 };

  await page.mouse.move(width / 2, height / 2);
  await step(page);
  await page.mouse.down();
  await step(page);
  await page.mouse.up();
  await step(page);

  await expect.poll(() => fullscreenElement(page)).toBe('game');
  await expect
    .poll(() => step(page))
    .toMatchObject({
      change: { state: 'waiting' },
      windowMode: 'fullscreen',
    });
});
