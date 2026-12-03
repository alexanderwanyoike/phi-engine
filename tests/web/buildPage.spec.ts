import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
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

/** The names of the test hooks in the bindings and the exports of the engine. */
const HOOKS = ['startStepped', 'gamehandle_stepFixed', 'gamehandle_state', 'gamehandle_capture'];

/** The hooks that the engine file and its bindings in the folder name. */
const hooksIn = async (folder: string): Promise<string[]> => {
  const files = await Promise.all(
    ['phi_web.js', 'phi_web_bg.wasm'].map((file) =>
      readFile(join(import.meta.dirname, 'page', folder, file), 'latin1'),
    ),
  );
  // gamehandle_capture must not find gamehandle_capturedKeys.
  return HOOKS.filter((hook) => files.some((text) => new RegExp(`${hook}(?![A-Za-z])`).test(text)));
};

test('the engine of the web build has no test hooks', async () => {
  // The engine of the tests has the hooks, so the search can find them.
  expect(await hooksIn('hooks')).toEqual(HOOKS);
  expect(await hooksIn('build')).toEqual([]);
});
