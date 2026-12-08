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

const cursorState = async (page: import('@playwright/test').Page): Promise<number> =>
  page.evaluate(async () => {
    await window.mouseLook.stepFixed({});
    return (await window.mouseLook.state()).positions.Probe[2];
  });

test('the browser waits for a click before it locks the cursor', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_accept: true } }));
  await expect.poll(() => cursorState(page)).toBe(1);
  expect(await page.evaluate(() => document.pointerLockElement)).toBeNull();

  await page.locator('canvas').click();
  await expect.poll(() => cursorState(page)).toBe(2);
  expect(await page.evaluate(() => document.pointerLockElement?.id)).toBe('game');

  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_back: true } }));
  await expect.poll(() => cursorState(page)).toBe(0);
  await expect.poll(() => page.evaluate(() => document.pointerLockElement?.id)).toBeUndefined();
});

test('a key press starts the lock and hidden mode releases it', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  const canvas = page.locator('canvas');
  await canvas.focus();
  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_accept: true } }));
  await expect.poll(() => cursorState(page)).toBe(1);
  await page.keyboard.press('KeyL');
  await expect.poll(() => cursorState(page)).toBe(2);
  expect(await page.evaluate(() => document.pointerLockElement?.id)).toBe('game');

  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_up: true } }));
  await expect.poll(() => cursorState(page)).toBe(3);
  await expect.poll(() => page.evaluate(() => document.pointerLockElement?.id)).toBeUndefined();
  await expect(canvas).toHaveCSS('cursor', 'none');
});

test('a modal menu frees the pointer and its close key restores the lock', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_accept: true } }));
  await expect.poll(() => cursorState(page)).toBe(1);
  await page.locator('canvas').click();
  await expect.poll(() => cursorState(page)).toBe(2);

  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_down: true } }));
  await expect.poll(() => cursorState(page)).toBe(0);
  await expect.poll(() => page.evaluate(() => document.pointerLockElement?.id)).toBeUndefined();
  await expect
    .poll(() => page.evaluate(async () => (await window.mouseLook.state()).texts))
    .toContain('Close');

  await page.keyboard.down('Enter');
  await page.evaluate(() => window.mouseLook.stepFixed({}));
  await page.keyboard.up('Enter');
  await expect.poll(() => cursorState(page)).toBe(2);
  expect(await page.evaluate(() => document.pointerLockElement?.id)).toBe('game');
});

test('the key that locks a pending cursor does not trigger its game action', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  await page.locator('canvas').focus();
  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_accept: true } }));
  await expect.poll(() => cursorState(page)).toBe(1);

  await page.mouse.move(100, 100);
  const pending = await page.evaluate(async () => {
    await window.mouseLook.stepFixed({});
    return (await window.mouseLook.state()).positions.Probe;
  });
  expect(pending).toEqual([0, 0, 1]);

  await page.keyboard.press('ArrowUp');
  await expect.poll(() => cursorState(page)).toBe(2);
  expect(await page.evaluate(() => document.pointerLockElement?.id)).toBe('game');
});
