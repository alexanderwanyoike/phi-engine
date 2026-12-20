import type { Page } from '@playwright/test';
import type { PauseReason } from 'phi-engine/game';
import { expect, openTestPage } from './fixtures';
import type { GameState } from './replayRecording';
import type { GameHandle, HookedGame } from './testPage';

/**
 * An empty frame has a few colours, such as the clear colour. A frame of Lampwarden has the
 * courtyard, light, shadow and the text of the interface, so it has many colours.
 */
export const FEWEST_COLOURS = 500;

/** Half of the night exposure in Sky.ts. */
export const HALF_NIGHT_EXPOSURE = 0.5;

/** The part of the step data that the tests read. */
export interface LastStep {
  phase: 'fixed_update' | 'update' | 'end_scene';
  /** The game time, in seconds. */
  elapsed: number;
  pause_reason: PauseReason | null;
  input: {
    keys: Record<string, { down: boolean }>;
    actions: Record<string, { down: boolean }>;
    axes: Record<string, number>;
    mouse_delta: [number, number];
    step_mouse_delta: [number, number];
  };
}

interface StepGlobals {
  __phiStep: (payload: string) => string;
  lastStep: LastStep;
  /** The game time of the last script step, in seconds. It is 0 before the first step. */
  time: number;
  titleReady: boolean;
  titleEnded: boolean;
  mainReady: boolean;
  exposure: number;
  game: GameHandle | HookedGame;
}

/**
 * Waits until the game time is `seconds` later than now. The game time goes forward only in the
 * frames of the game, and not while the game is paused. A slow computer waits longer, but the
 * game gets to the same state.
 */
export const waitForGameTime = async (page: Page, seconds: number): Promise<void> => {
  const now = await page.evaluate(() => (globalThis as unknown as StepGlobals).time);
  await page.waitForFunction(
    (end) => (globalThis as unknown as StepGlobals).time >= end,
    now + seconds,
  );
};

/**
 * Starts Lampwarden, and keeps the data of each script step in `lastStep` on the page. Then
 * Enter presses Start, the first button of the title, and the game scene starts. Gives the keys
 * that the game captures. With `hooks`, the page has the engine with the test hooks, and
 * `gameState` can read the game.
 */
export const startLampwarden = async (
  page: Page,
  { hooks = false, basic = false } = {},
): Promise<string[]> => {
  await openTestPage(page, { hooks, backend: basic ? 'basic' : 'standard' });
  const capturedKeys = await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as StepGlobals;
    const step = globals.__phiStep;
    globals.time = 0;
    globals.titleReady = false;
    globals.titleEnded = false;
    globals.mainReady = false;
    globals.exposure = 0;
    globals.__phiStep = (payload) => {
      globals.lastStep = JSON.parse(payload) as LastStep;
      globals.time = globals.lastStep.elapsed;
      globals.titleReady ||= globals.lastStep.phase === 'update';
      globals.titleEnded ||= globals.lastStep.phase === 'end_scene';
      const result = step(payload);
      if (globals.titleEnded && globals.lastStep.phase === 'update') {
        globals.mainReady = true;
        const commands = JSON.parse(result) as { op: string; exposure?: number | null }[];
        for (const command of commands) {
          if (command.op === 'set_post_process' && command.exposure != null) {
            globals.exposure = command.exposure;
          }
        }
      }
      return result;
    };
    globals.game = await phi.start(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
    return globals.game.capturedKeys();
  });
  // The host can return before the title has run its first script update.
  await page.waitForFunction(() => (globalThis as unknown as StepGlobals).titleReady);
  await page.locator('canvas').focus();
  // Hold Enter until the main scene has run its first update.
  await page.keyboard.down('Enter');
  await page.waitForFunction(() => (globalThis as unknown as StepGlobals).mainReady);
  await page.keyboard.up('Enter');
  expect(
    await page.evaluate(() => (globalThis as unknown as StepGlobals).titleEnded),
    'the title ends after Enter',
  ).toBe(true);
  return capturedKeys;
};

/** The data of the last script step. */
export const lastStep = (page: Page): Promise<LastStep> =>
  page.evaluate(() => (globalThis as unknown as StepGlobals).lastStep);

/** The state of the game that `startLampwarden` started with `hooks`. */
export const gameState = (page: Page): Promise<GameState> =>
  page.evaluate(() => {
    const { game } = globalThis as unknown as StepGlobals;
    if (!('state' in game)) {
      throw new Error('the game has no test hooks, so start Lampwarden with hooks');
    }
    return game.state();
  });

/** Stops the game that `startLampwarden` started. */
export const stopLampwarden = (page: Page): Promise<void> =>
  page.evaluate(() => (globalThis as unknown as StepGlobals).game.stop());

/** The exposure that Sky gives to the renderer in the main scene. */
export const mainSceneExposure = (page: Page): Promise<number> =>
  page.evaluate(() => (globalThis as unknown as StepGlobals).exposure);

/** Waits until the main scene has reached the specified exposure. */
export const waitForMainSceneExposure = async (page: Page, exposure: number): Promise<void> => {
  await page.waitForFunction(
    (minimum) => (globalThis as unknown as StepGlobals).exposure >= minimum,
    exposure,
  );
};
