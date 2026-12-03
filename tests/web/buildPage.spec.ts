import { expect, test } from './fixtures';

test('the page of the web build starts the game, and only the game keys lose their default action', async ({
  page,
}) => {
  // The page reads the step function of the bundle once, when the game starts. This script
  // runs before the bundle, so it counts the steps of the function that the bundle sets.
  await page.addInitScript(() => {
    const globals = globalThis as unknown as { steps: number };
    globals.steps = 0;
    // Until the bundle sets its step function, the global stays undefined, as without this script.
    let countedStep: ((payload: string) => string) | undefined;
    Object.defineProperty(globalThis, '__phiStep', {
      configurable: true,
      get: () => countedStep,
      set: (bundleStep: (payload: string) => string) => {
        countedStep = (payload) => {
          globals.steps += 1;
          return bundleStep(payload);
        };
      },
    });
  });
  await page.goto('/build/index.html');
  const canvas = page.locator('canvas');
  // The page clears the status when the game starts without an error.
  await expect(page.getByRole('status')).toHaveText('', { timeout: 30_000 });
  const steps = () => page.evaluate(() => (globalThis as unknown as { steps: number }).steps);
  // A second step shows that the frame loop goes on after the first step.
  await expect.poll(steps, { timeout: 15_000 }).toBeGreaterThan(1);
  await expect(page.getByRole('status'), 'no script error after the steps').toHaveText('');
  await page.evaluate(() => {
    const globals = globalThis as unknown as { prevented: Record<string, boolean> };
    globals.prevented = {};
    window.addEventListener('keydown', (event) => {
      globals.prevented[event.code] = event.defaultPrevented;
    });
  });

  await canvas.focus();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Space');
  await page.keyboard.press('Tab');

  const prevented = await page.evaluate(
    () => (globalThis as unknown as { prevented: Record<string, boolean> }).prevented,
  );
  expect(prevented).toEqual({ ArrowDown: true, Space: true, Tab: false });
});
