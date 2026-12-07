import type { Page } from '@playwright/test';
import type { PauseReason } from 'phi-engine/game';
import { expect, test } from './fixtures';
import { lastStep, startLampwarden } from './lampwardenSteps';

/** The pause reason and the held keys that the scripts got in their last step. */
const pauseAndKeys = async (page: Page): Promise<[PauseReason | null, string[]]> => {
  const step = await lastStep(page);
  const down = Object.entries(step.input.keys).filter(([, record]) => record.down);
  return [step.pause_reason, down.map(([key]) => key)];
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
