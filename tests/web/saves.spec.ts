import { expect, openTestPage, test } from './fixtures';

test('a slot is still there after a reload of the page', async ({ page }) => {
  await openTestPage(page, { hooks: true });
  const saved = await page.evaluate(() => {
    const saves = new window.phi.TestStorage('Game A');
    return saves.save('main', '{"level":4}');
  });
  expect(saved).toBe('saved');

  await openTestPage(page, { hooks: true });

  const loaded = await page.evaluate(() => new window.phi.TestStorage('Game A').load('main'));
  expect(loaded).toBe('{"level":4}');
});
