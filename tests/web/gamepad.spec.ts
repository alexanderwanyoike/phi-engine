import { expect, test } from './fixtures';
import { lastStep, startLampwarden } from './lampwardenSteps';

/** The parts of a standard `Gamepad` that the engine reads. */
interface TestGamepad {
  axes: number[];
  buttons: { pressed: boolean; value: number }[];
}

test('the button and the stick of a gamepad give their action and axis to the scripts', async ({
  page,
}) => {
  // The browser test has no gamepad, so the page gets one from this function. A browser
  // gives a new gamepad object for each call, so the test changes the object in place.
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
  await startLampwarden(page);
  const lightAndMove = async () => {
    const { input } = await lastStep(page);
    return [input.actions_pressed.light, input.axes.move_x];
  };
  await expect.poll(lightAndMove).toEqual([false, 0]);

  await page.evaluate(() => {
    const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
    // Button 0 is the south button, and axis 0 is the left stick X, in the standard mapping.
    testGamepad.buttons[0] = { pressed: true, value: 1 };
    testGamepad.axes[0] = 1;
  });

  await expect.poll(lightAndMove).toEqual([true, 1]);
});
