import { expect, test } from './fixtures';

test('Standard starts when Full bindings fail and the Full WASM request is still pending', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', {
      value: { requestAdapter: () => Promise.resolve({}) },
    });
  });
  const requested: string[] = [];
  const warnings: string[] = [];
  page.on('request', (request) => requested.push(new URL(request.url()).pathname));
  page.on('console', (message) => {
    if (message.type() === 'warning') warnings.push(message.text());
  });

  let finish = () => {};
  const finished = new Promise<void>((resolve) => {
    finish = resolve;
  });
  await page.route('**/full/phi_web_bg.wasm', () => finished);
  const fullWasm = page.waitForRequest('**/full/phi_web_bg.wasm');
  await page.route('**/full/phi_web.js', async (route) => {
    await fullWasm;
    await route.fulfill({ contentType: 'text/javascript', body: 'export const unexpected = 1;' });
  });

  try {
    await page.goto('/build/index.html?play&level=full');

    await expect(page.locator('canvas')).toBeFocused({ timeout: 15_000 });
    await expect(page.getByRole('alert')).toBeHidden();
    expect(requested.filter((path) => path.endsWith('.wasm'))).toEqual([
      '/build/full/phi_web_bg.wasm',
      '/build/phi_web_bg.wasm',
    ]);
    const gameFiles = requested.filter((path) => path.startsWith('/build/game/'));
    expect(gameFiles).toContain('/build/game/scripts.js');
    expect(new Set(gameFiles).size).toBe(gameFiles.length);
    expect(warnings).toEqual(
      expect.arrayContaining([
        expect.stringMatching(/Full.*full\/phi_web\.js.*no start or init function/i),
      ]),
    );
  } finally {
    finish();
  }
});
