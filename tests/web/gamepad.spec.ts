import { expect, test } from './fixtures';
import { lastStep, startLampwarden } from './lampwardenSteps';
import { installTestGamepad, type TestGamepad } from './testGamepad';

test('the button and the stick of a gamepad give their action and axis to the scripts', async ({
  page,
}) => {
  await installTestGamepad(page);
  await startLampwarden(page);
  const lightAndMove = async () => {
    const { input } = await lastStep(page);
    return [input.actions.light?.down ?? false, input.axes.move_x];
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

test('an inverted analog axis gives the opposite value in the browser', async ({ page }) => {
  await installTestGamepad(page);
  await page.route('**/build/game/phi.toml', async (route) => {
    const response = await route.fetch();
    const manifest = await response.text();
    const invertedManifest = manifest.replace(
      '[input.axes.move_forward]',
      '[input.axes.move_forward]\ninvert_gamepad_axis = true',
    );
    await route.fulfill({
      response,
      body: `${invertedManifest}\n[input.axes.probe_normal]\ngamepad_axis = "LeftStickY"\n`,
    });
  });
  await startLampwarden(page);
  const axes = async (): Promise<[number, number]> => {
    const { input } = await lastStep(page);
    return [input.axes.move_forward, input.axes.probe_normal];
  };
  await expect.poll(axes).toEqual([0, 0]);
  await page.evaluate(() => {
    const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
    testGamepad.axes[1] = -1;
  });
  await expect.poll(axes).toEqual([-1, 1]);
  await page.evaluate(() => {
    const { testGamepad } = globalThis as unknown as { testGamepad: TestGamepad };
    testGamepad.axes[1] = 0.5;
  });
  // gilrs applies its own device deadzone. Compare with the same non-inverted binding.
  await expect
    .poll(async () => {
      const [inverted, normal] = await axes();
      return inverted > 0 && inverted < 1 && inverted === -normal;
    })
    .toBe(true);
});

test('a test page gets an empty gamepad list in place of the gamepads of the computer', async ({
  page,
}) => {
  await startLampwarden(page);
  // A pulse of the game must not move the motors of a real gamepad on the computer of a test.
  const list = await page.evaluate(() => ({
    native: navigator.getGamepads.toString().includes('[native code]'),
    pads: navigator.getGamepads().length,
  }));
  expect(list).toEqual({ native: false, pads: 0 });
});
