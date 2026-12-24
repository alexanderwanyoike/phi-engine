import type { BrowserContext, Page } from '@playwright/test';

/** The parts of a standard `Gamepad` that the engine reads. */
export interface TestGamepad {
  timestamp: number;
  axes: number[];
  buttons: { pressed: boolean; value: number }[];
  vibrationActuator: FakeActuator | null;
}

/** The parts of a `GamepadHapticActuator` that the engine uses. A test can replace them. */
export interface FakeActuator {
  effects: string[];
  playEffect(type: string, params: Record<string, number>): Promise<string>;
  reset(): Promise<string>;
}

/** A call that the engine made on the fake vibration actuator of a test gamepad. */
export type ActuatorCall =
  | { pad: number; call: 'playEffect'; type: string; params: Record<string, number> }
  | { pad: number; call: 'reset' };

export interface TestGamepadOptions {
  /** Gives each gamepad a fake `vibrationActuator` that records each call in `actuatorCalls`. */
  actuator?: boolean;
  /** The number of gamepads. The timestamp of each pad is its index, so the last one is newest. */
  pads?: number;
}

export async function installTestGamepad(
  page: Page,
  { actuator = false, pads = 1 }: TestGamepadOptions = {},
): Promise<void> {
  // The browser test has no gamepad, so the page gets these test gamepads. Each call gives the
  // same objects, so a change to one is the next state of that gamepad. The fake list replaces
  // the list of the browser before the game starts, so a test never uses a real gamepad.
  await page.addInitScript(
    ({ withActuator, count }) => {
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
      const gamepads = Array.from({ length: count }, (_, index) => ({
        id: 'Test gamepad (STANDARD GAMEPAD Vendor: 045e Product: 028e)',
        index,
        connected: true,
        mapping: 'standard',
        timestamp: index,
        axes: [0, 0, 0, 0],
        buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })),
        vibrationActuator: withActuator ? fakeActuator(index) : null,
      }));
      const globals = globalThis as unknown as {
        testGamepad: TestGamepad;
        testGamepads: TestGamepad[];
        actuatorCalls: ActuatorCall[];
      };
      [globals.testGamepad] = gamepads;
      globals.testGamepads = gamepads;
      globals.actuatorCalls = calls;
      navigator.getGamepads = () => gamepads as unknown as Gamepad[];
    },
    { withActuator: actuator, count: pads },
  );
}

/** The calls on the fake actuators, in their order. */
export const actuatorCalls = (page: Page): Promise<ActuatorCall[]> =>
  page.evaluate(() => (globalThis as unknown as { actuatorCalls: ActuatorCall[] }).actuatorCalls);

/**
 * Gives the pages an empty gamepad list, so that no pulse moves the motors of a real gamepad on
 * the computer. The order of init scripts is not defined, so the list stays as it is when
 * `installTestGamepad` gave the fake gamepads first.
 */
export async function hideRealGamepads(target: BrowserContext | Page): Promise<void> {
  await target.addInitScript(() => {
    if (!('testGamepads' in globalThis)) navigator.getGamepads = () => [];
  });
}
