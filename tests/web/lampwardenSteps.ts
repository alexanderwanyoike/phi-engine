import type { Page } from '@playwright/test';
import type { PauseReason } from 'phi-engine/game';
import { expect, openTestPage } from './fixtures';

/**
 * An empty frame has one colour, such as the clear colour. A frame of Lampwarden has the
 * courtyard, light, shadow and the text of the interface, so it has many colours.
 */
export const FEWEST_COLOURS = 500;

/** The part of the step data that the tests read. */
export interface LastStep {
  phase: 'fixed_update' | 'update' | 'end_scene';
  pause_reason: PauseReason | null;
  input: {
    keys_down: string[];
    actions_pressed: Record<string, boolean>;
    axes: Record<string, number>;
  };
}

interface StepGlobals {
  __phiStep: (payload: string) => string;
  lastStep: LastStep;
  titleEnded: boolean;
}

/**
 * Starts Lampwarden, and keeps the data of each script step in `lastStep` on the page. Then
 * Enter presses Start, the first button of the title, and the game scene starts. Gives the keys
 * that the game captures.
 */
export const startLampwarden = async (page: Page): Promise<string[]> => {
  await openTestPage(page);
  const capturedKeys = await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as StepGlobals;
    const step = globals.__phiStep;
    globals.titleEnded = false;
    globals.__phiStep = (payload) => {
      globals.lastStep = JSON.parse(payload) as LastStep;
      globals.titleEnded ||= globals.lastStep.phase === 'end_scene';
      return step(payload);
    };
    const game = await phi.start(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
    return game.capturedKeys();
  });
  await page.locator('canvas').focus();
  // A key must stay down for a frame, so the test releases it after the scene change.
  await page.keyboard.down('Enter');
  await expect
    .poll(() => page.evaluate(() => (globalThis as unknown as StepGlobals).titleEnded))
    .toBe(true);
  await page.keyboard.up('Enter');
  return capturedKeys;
};

/** The data of the last script step. */
export const lastStep = (page: Page): Promise<LastStep> =>
  page.evaluate(() => (globalThis as unknown as StepGlobals).lastStep);
