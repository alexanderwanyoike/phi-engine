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

const pauseState = async (page: import('@playwright/test').Page): Promise<number[]> =>
  page.evaluate(async () => (await window.mouseLook.state()).positions.PauseProbe);

const startLiveLock = async (page: import('@playwright/test').Page): Promise<void> => {
  await page.goto('/mouse-look.html?live');
  await page.waitForFunction(() => window.mouseLook !== undefined);
  await page.locator('canvas').focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => pauseState(page)).toEqual([0, 0, 2]);
  expect(await page.evaluate(() => document.pointerLockElement?.id)).toBe('game');
};

test('a browser lock end gives exactly one pause press', async ({ page }) => {
  await startLiveLock(page);
  await page.evaluate(() => document.exitPointerLock());
  await expect.poll(() => pauseState(page)).toEqual([1, 1, 1]);
  await expect.poll(() => page.evaluate(() => document.pointerLockElement)).toBeNull();
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      }),
  );
  expect(await pauseState(page)).toEqual([1, 1, 1]);
});

test('a blur while locked causes a focus pause without an Escape press', async ({ page }) => {
  await startLiveLock(page);
  await page.locator('canvas').blur();
  await expect.poll(() => pauseState(page)).toEqual([0, 2, 1]);
  await expect.poll(() => page.evaluate(() => document.pointerLockElement)).toBeNull();
  await page.locator('canvas').focus();
  await expect.poll(() => pauseState(page)).toEqual([0, 0, 1]);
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

test('a lock request that finishes after a blur stays pending', async ({ page }) => {
  await page.goto('/mouse-look.html');
  await page.waitForFunction(() => window.mouseLook !== undefined);

  // Complete the DOM request after the blur, independently of the browser's scheduling.
  await page.evaluate(() => {
    const canvas = document.querySelector('canvas');
    if (!canvas) throw new Error('No test canvas');
    let locked: Element | null = null;
    let finishRequest: (() => void) | undefined;
    Object.defineProperty(document, 'pointerLockElement', { get: () => locked });
    Object.defineProperty(canvas, 'requestPointerLock', {
      value: () => {
        canvas.dataset.requests = '1';
        return new Promise<void>((resolve) => {
          finishRequest = resolve;
        });
      },
    });
    document.addEventListener('test-lock-complete', () => {
      locked = canvas;
      document.dispatchEvent(new Event('pointerlockchange'));
      finishRequest?.();
    });
    Object.defineProperty(document, 'exitPointerLock', {
      value: () => {
        locked = null;
        canvas.dataset.released = '1';
        queueMicrotask(() => document.dispatchEvent(new Event('pointerlockchange')));
      },
    });
  });

  const canvas = page.locator('canvas');
  await page.evaluate(() => window.mouseLook.stepFixed({ actions: { ui_accept: true } }));
  await expect.poll(() => cursorState(page)).toBe(1);
  await canvas.click();
  await expect(canvas).toHaveAttribute('data-requests', '1');
  await canvas.blur();
  await expect.poll(() => cursorState(page)).toBe(1);
  await canvas.focus();
  await page.evaluate(() => document.dispatchEvent(new Event('test-lock-complete')));

  await expect(canvas).toHaveAttribute('data-released', '1');
  await expect.poll(() => cursorState(page)).toBe(1);
});
