import type { Page } from '@playwright/test';

/** The parts of a standard `Gamepad` that the engine reads. */
export interface TestGamepad {
  axes: number[];
  buttons: { pressed: boolean; value: number }[];
}

/** A call that the engine made on the fake vibration actuator of a test gamepad. */
export type ActuatorCall =
  | { pad: number; call: 'playEffect'; type: string; params: Record<string, number> }
  | { pad: number; call: 'reset' };

export interface TestGamepadOptions {
  /** Gives the gamepad a fake `vibrationActuator` that records each call in `actuatorCalls`. */
  actuator?: boolean;
}

export async function installTestGamepad(
  page: Page,
  { actuator = false }: TestGamepadOptions = {},
): Promise<void> {
  // The browser test has no gamepad, so the page gets this test gamepad. Each call gives the
  // same object, so a change to it is the next state of the gamepad. The fake list replaces the
  // list of the browser before the game starts, so a test never uses a real gamepad.
  await page.addInitScript((withActuator) => {
    const calls: ActuatorCall[] = [];
    const fakeActuator = (pad: number) => ({
      effects: ['dual-rumble'],
      playEffect(type: string, params: Record<string, number>): Promise<string> {
        calls.push({ pad, call: 'playEffect', type, params: { ...params } });
        return Promise.resolve('complete');
      },
      reset(): Promise<string> {
        calls.push({ pad, call: 'reset' });
        return Promise.resolve('complete');
      },
    });
    const gamepad = {
      id: 'Test gamepad (STANDARD GAMEPAD Vendor: 045e Product: 028e)',
      index: 0,
      connected: true,
      mapping: 'standard',
      timestamp: 0,
      axes: [0, 0, 0, 0],
      buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })),
      vibrationActuator: withActuator ? fakeActuator(0) : null,
    };
    const globals = globalThis as unknown as {
      testGamepad: TestGamepad;
      actuatorCalls: ActuatorCall[];
    };
    globals.testGamepad = gamepad;
    globals.actuatorCalls = calls;
    navigator.getGamepads = () => [gamepad as unknown as Gamepad];
  }, actuator);
}

/** The calls on the fake actuators, in their order. */
export const actuatorCalls = (page: Page): Promise<ActuatorCall[]> =>
  page.evaluate(() => (globalThis as unknown as { actuatorCalls: ActuatorCall[] }).actuatorCalls);
