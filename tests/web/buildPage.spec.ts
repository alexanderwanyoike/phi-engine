import { expect, test } from './fixtures';

test('the page of the web build starts the game, and only the game keys lose their default action', async ({
  page,
}) => {
  await page.goto('/build/index.html');
  const canvas = page.locator('canvas');
  // The status display script writes this text, and the window host gives it to the canvas.
  await expect(canvas).toHaveAttribute('alt', /^Lampwarden: Night 1/, { timeout: 30_000 });
  await expect(page.getByRole('status')).toHaveText('');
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
