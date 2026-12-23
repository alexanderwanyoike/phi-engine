import type { Page } from '@playwright/test';

/** The parts of a standard `Gamepad` that the engine reads. */
export interface TestGamepad {
  axes: number[];
  buttons: { pressed: boolean; value: number }[];
}

export async function installTestGamepad(page: Page): Promise<void> {
  // The browser test has no gamepad, so the page gets this test gamepad. Each call gives the
  // same object, so a change to it is the next state of the gamepad.
  await page.addInitScript(() => {
    const gamepad = {
      id: 'Test gamepad (STANDARD GAMEPAD Vendor: 045e Product: 028e)',
      index: 0,
      connected: true,
      mapping: 'standard',
      timestamp: 0,
      axes: [0, 0, 0, 0],
      buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })),
    };
    (globalThis as unknown as { testGamepad: TestGamepad }).testGamepad = gamepad;
    navigator.getGamepads = () => [gamepad as unknown as Gamepad];
  });
}
