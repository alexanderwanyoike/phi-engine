import type { Page } from '@playwright/test';
import type { PauseReason } from 'phi-engine/game';
import { expect, test } from './fixtures';
import { lastStep, startLampwarden } from './lampwardenSteps';

/** Waits for this number of animation frames, so that the page can act on the last key. */
const waitFrames = (page: Page, frames: number): Promise<void> =>
  page.evaluate(
    (count) =>
      new Promise<void>((resolve) => {
        const next = (left: number) => {
          if (left === 0) {
            resolve();
          } else {
            requestAnimationFrame(() => next(left - 1));
          }
        };
        next(count);
      }),
    frames,
  );

/** The pause reason and the held keys that the scripts got in their last step. */
const pauseAndKeys = async (page: Page): Promise<[PauseReason | null, string[]]> => {
  const step = await lastStep(page);
  return [step.pause_reason, step.input.keys_down];
};

test('Tab moves the focus from the canvas to the next element of the page', async ({ page }) => {
  await startLampwarden(page);
  await page.evaluate(() => {
    const next = document.createElement('button');
    next.textContent = 'Next';
    document.body.append(next);
  });

  await page.locator('canvas').focus();
  await page.keyboard.press('Tab');

  await expect(page.getByRole('button', { name: 'Next' })).toBeFocused();
});

test('the game keys do not scroll the page, and the other keys keep their default action', async ({
  page,
}) => {
  await startLampwarden(page);
  await page.evaluate(() => {
    document.body.style.height = '5000px';
    const globals = globalThis as unknown as { prevented: Record<string, boolean> };
    globals.prevented = {};
    // The window gets each key after the canvas and its listeners.
    window.addEventListener('keydown', (event) => {
      globals.prevented[event.code] = event.defaultPrevented;
    });
  });

  await page.locator('canvas').focus();
  // Lampwarden moves with the arrow keys and lights a lamp with Space.
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Space');
  await waitFrames(page, 10);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  // A busy page can scroll late, so the test reads the default action of the other key.
  await page.keyboard.press('PageDown');

  const prevented = await page.evaluate(
    () => (globalThis as unknown as { prevented: Record<string, boolean> }).prevented,
  );
  expect(prevented).toEqual({ ArrowDown: true, Space: true, PageDown: false });
});

test('a blur releases the keys and pauses the game for focus, and the focus resumes it', async ({
  page,
}) => {
  await startLampwarden(page);
  const canvas = page.locator('canvas');
  await canvas.focus();
  await page.keyboard.down('KeyD');
  await expect.poll(() => pauseAndKeys(page)).toEqual([null, ['D']]);

  await canvas.blur();
  await expect.poll(() => pauseAndKeys(page)).toEqual(['focus', []]);
  await page.keyboard.up('KeyD');

  await canvas.focus();
  await expect.poll(() => pauseAndKeys(page)).toEqual([null, []]);
});
