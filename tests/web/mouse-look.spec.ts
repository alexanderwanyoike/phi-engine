import { expect, test } from './fixtures';

test('mouse movement over the canvas reaches the next fixed step once', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  await page.mouse.click(100, 100);
  await page.evaluate(() => window.mouseLook.stepFixed({}));

  await page.mouse.move(112, 91);
  const movement = await page.evaluate(async () => {
    await window.mouseLook.stepFixed({});
    return (await window.mouseLook.state()).positions.Probe;
  });
  expect(movement).toEqual([12, -9, 0]);

  const next = await page.evaluate(async () => {
    await window.mouseLook.stepFixed({});
    return (await window.mouseLook.state()).positions.Probe;
  });
  expect(next).toEqual([0, 0, 0]);
});
