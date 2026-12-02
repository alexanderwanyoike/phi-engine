import type { Page } from '@playwright/test';
import type { PauseReason } from 'phi-engine/game';
import { openTestPage } from './fixtures';

/** The part of the step data that the tests read. */
export interface LastStep {
  pause_reason: PauseReason | null;
  input: {
    keys_down: string[];
    actions_pressed: Record<string, boolean>;
    axes: Record<string, number>;
  };
}

/** Starts Lampwarden, and keeps the data of each script step in `lastStep` on the page. */
export const startLampwarden = async (page: Page): Promise<void> => {
  await openTestPage(page);
  await page.evaluate(async () => {
    const { phi } = window;
    const globals = globalThis as unknown as {
      __phiStep: (payload: string) => string;
      lastStep: LastStep;
    };
    const step = globals.__phiStep;
    globals.__phiStep = (payload) => {
      globals.lastStep = JSON.parse(payload) as LastStep;
      return step(payload);
    };
    await phi.start(phi.canvas, await phi.lampwarden(), {
      onError: (error) => {
        throw error;
      },
    });
  });
};

/** The data of the last script step. */
export const lastStep = (page: Page): Promise<LastStep> =>
  page.evaluate(() => (globalThis as unknown as { lastStep: LastStep }).lastStep);
