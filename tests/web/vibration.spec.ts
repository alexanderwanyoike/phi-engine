import type { Page } from '@playwright/test';
import { expect, openTestPage, test } from './fixtures';
import { scriptGame, serveScripts } from './scriptGame';
import type { GameError, GameFiles, HookedGame } from './testPage';
import { actuatorCalls, installTestGamepad, type TestGamepad } from './testGamepad';

declare global {
  interface Window {
    vibrationGame: HookedGame;
  }
}

const FIXTURE = '../../crates/phi_engine/tests/fixtures/script_vibration/scripts/index.ts';

/** Starts a stepped game with one entity that has the script `component`. */
const startGame = async (page: Page, component: string): Promise<void> => {
  await serveScripts(page, FIXTURE);
  await openTestPage(page, { hooks: true });
  await page.evaluate(
    async (files: GameFiles) => {
      window.vibrationGame = await window.phi.startStepped(window.phi.canvas, files, {
        onError: (error) => {
          throw error;
        },
      });
    },
    scriptGame('Vibration check', component, {}),
  );
};

const stepFixed = (page: Page, steps: number): Promise<void> =>
  page.evaluate(async (count) => {
    const game = window.vibrationGame;
    await Array.from({ length: count }).reduce<Promise<void>>(
      (previous) => previous.then(() => game.stepFixed({})),
      Promise.resolve(),
    );
  }, steps);

test('a pulse calls playEffect one time with dual-rumble, its milliseconds and its levels', async ({
  page,
}) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'PulseOnce');

  // PulseOnce plays { strength: 0.5, seconds: 0.1 } in its third fixed step. The window host
  // sends the command after the event of the step, so the call can come after the promise.
  await stepFixed(page, 4);
  const played = [
    {
      pad: 0,
      call: 'playEffect',
      type: 'dual-rumble',
      params: { duration: 100, strongMagnitude: 0.5, weakMagnitude: 0.5 },
    },
  ];
  await expect.poll(() => actuatorCalls(page)).toEqual(played);

  await stepFixed(page, 2);
  expect(await actuatorCalls(page)).toEqual(played);
});

/** The engine keeps the levels as 32-bit numbers, so the magnitudes are close to the levels. */
const dualRumble = (pad: number, duration: number, strong: number, weak: number) => ({
  pad,
  call: 'playEffect',
  type: 'dual-rumble',
  params: {
    duration,
    strongMagnitude: expect.closeTo(strong, 6),
    weakMagnitude: expect.closeTo(weak, 6),
  },
});

test('Input.stopVibration resets the actuator of the mix', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'StopLater');

  // StopLater plays { low: 0.6, high: 0.2, seconds: 2 } in its first frame and stops it in its
  // fourth frame.
  await stepFixed(page, 5);

  await expect
    .poll(() => actuatorCalls(page))
    .toEqual([dualRumble(0, 2000, 0.6, 0.2), { pad: 0, call: 'reset' }]);
});

test('a pulse plays on the gamepad with the newest timestamp, and its reset goes to the same pad', async ({
  page,
}) => {
  await installTestGamepad(page, { actuator: true, pads: 2 });
  await startGame(page, 'StopLater');

  await stepFixed(page, 2);
  await page.evaluate(() => {
    const { testGamepads } = globalThis as unknown as { testGamepads: TestGamepad[] };
    testGamepads[0].timestamp = 5;
  });
  await stepFixed(page, 3);

  await expect
    .poll(() => actuatorCalls(page))
    .toEqual([dualRumble(1, 2000, 0.6, 0.2), { pad: 1, call: 'reset' }]);
});

test('a lost focus resets the actuator', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'PulseOnStart');
  await page.locator('canvas').focus();
  await stepFixed(page, 2);
  await expect.poll(() => actuatorCalls(page)).toEqual([dualRumble(0, 3000, 0.4, 0.4)]);

  await page.locator('canvas').blur();
  await stepFixed(page, 2);

  await expect
    .poll(() => actuatorCalls(page))
    .toEqual([dualRumble(0, 3000, 0.4, 0.4), { pad: 0, call: 'reset' }]);
});

test('a game pause resets the actuator', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'PauseLater');

  // PauseLater plays { strength: 0.5, seconds: 3 } in its first frame and pauses in its third.
  await stepFixed(page, 4);

  await expect
    .poll(() => actuatorCalls(page))
    .toEqual([dualRumble(0, 3000, 0.5, 0.5), { pad: 0, call: 'reset' }]);
});

/** Steps the game until ReadStatus reports, and gives the last status that it read. */
const lastStatus = async (page: Page): Promise<string> => {
  await stepFixed(page, 9);
  const names = await page.evaluate(async () =>
    Object.keys((await window.vibrationGame.state()).positions),
  );
  const label = 'statuses ';
  const report = names.find((name) => name.startsWith(label));
  if (report === undefined) throw new Error(`ReadStatus reported nothing: ${names.join()}`);
  return (JSON.parse(report.slice(label.length)) as string[]).at(-1) ?? 'none';
};

test('a gamepad with a vibrationActuator that has dual-rumble is ready', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'ReadStatus');

  expect(await lastStatus(page)).toBe('ready');
});

test('a gamepad whose vibrationActuator is null has no motors', async ({ page }) => {
  await installTestGamepad(page);
  await startGame(page, 'ReadStatus');

  expect(await lastStatus(page)).toBe('no-motors');
});

test('an actuator with no dual-rumble in its effects is unsupported', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await page.addInitScript(() => {
    const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
    if (testGamepad.vibrationActuator) testGamepad.vibrationActuator.effects = ['trigger-rumble'];
  });
  await startGame(page, 'ReadStatus');

  expect(await lastStatus(page)).toBe('unsupported');
});

test('a browser with no vibrationActuator on its gamepads is unsupported', async ({ page }) => {
  await page.addInitScript(() => {
    Reflect.deleteProperty(Gamepad.prototype, 'vibrationActuator');
  });
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'ReadStatus');

  expect(await lastStatus(page)).toBe('unsupported');
});

test('an effect that the browser refuses gives one debug line and no page error', async ({
  page,
}) => {
  await installTestGamepad(page, { actuator: true });
  await page.addInitScript(() => {
    const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
    const actuator = testGamepad.vibrationActuator;
    if (actuator === null) return;
    actuator.playEffect = () => Promise.resolve('invalid-parameter');
    actuator.reset = () => Promise.reject(new Error('the gamepad is gone'));
  });
  const lines: { type: string; text: string }[] = [];
  page.on('console', (message) => lines.push({ type: message.type(), text: message.text() }));
  await serveScripts(page, FIXTURE);
  await openTestPage(page, { hooks: true, log: 'debug' });
  await page.evaluate(
    async (files: GameFiles) => {
      window.vibrationGame = await window.phi.startStepped(window.phi.canvas, files, {
        onError: (error) => {
          throw error;
        },
      });
    },
    scriptGame('Vibration check', 'StopLater', {}),
  );

  await stepFixed(page, 5);

  const refused = () =>
    lines.filter(({ text }) => text.includes('invalid-parameter') || text.includes('is gone'));
  await expect.poll(() => refused().length).toBe(2);
  expect(refused().map(({ type }) => type)).toEqual(['debug', 'debug']);
});

test('the first script error resets the actuator, and no effect plays after it', async ({
  page,
  pageErrors,
}) => {
  await installTestGamepad(page, { actuator: true });
  await serveScripts(page, FIXTURE);
  await openTestPage(page, { hooks: true });
  const message = await page.evaluate(
    async (files: GameFiles) => {
      const { phi } = window;
      const globals = globalThis as unknown as { __phiStep: (payload: string) => string };
      const step = globals.__phiStep;
      let count = 0;
      globals.__phiStep = (payload) => {
        count += 1;
        if (count > 10) throw new Error('the test script failed');
        return step(payload);
      };
      const error = await new Promise<GameError>((resolve, reject) => {
        phi.start(phi.canvas, files, { onError: resolve }).catch(reject);
      });
      // The game steps once in each animation frame, so ten frames show that it stopped.
      await new Promise<void>((resolve) => {
        const waitFrames = (left: number) => {
          if (left === 0) resolve();
          else requestAnimationFrame(() => waitFrames(left - 1));
        };
        waitFrames(10);
      });
      return error.message;
    },
    scriptGame('Vibration check', 'PulseOnStart', {}),
  );

  expect(message).toContain('the test script failed');
  expect(await actuatorCalls(page)).toEqual([
    dualRumble(0, 3000, 0.4, 0.4),
    { pad: 0, call: 'reset' },
  ]);
  expect(pageErrors).toEqual([expect.stringContaining('the test script failed')]);
  pageErrors.splice(0);
});

test('a stop of the game resets the actuator', async ({ page }) => {
  await installTestGamepad(page, { actuator: true });
  await startGame(page, 'PulseOnStart');
  await stepFixed(page, 2);
  await expect.poll(() => actuatorCalls(page)).toEqual([dualRumble(0, 3000, 0.4, 0.4)]);

  await page.evaluate(() => window.vibrationGame.stop());

  await expect
    .poll(() => actuatorCalls(page))
    .toEqual([dualRumble(0, 3000, 0.4, 0.4), { pad: 0, call: 'reset' }]);
});
