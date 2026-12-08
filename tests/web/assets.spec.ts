import { expect, openTestPage, test } from './fixtures';

test('the browser fetches a listed asset only when it is requested', async ({ page }) => {
  const path = 'assets/models/fixture.bin';
  const data = [0, 1, 255, 42];
  let requests = 0;
  await page.route(`**/game/${path}`, (route) => {
    requests += 1;
    return route.fulfill({
      body: Buffer.from(data),
      contentType: 'application/octet-stream',
    });
  });
  await openTestPage(page, { hooks: true });
  const bytes = await page.evaluate(async (asset) => {
    const files = { ...(await window.phi.lampwarden()), assets: [asset] };
    const game = await window.phi.startStepped(window.phi.canvas, files, {
      onError: () => {},
    });
    try {
      return Array.from(await game.readAsset(asset));
    } finally {
      game.stop();
    }
  }, path);
  expect(bytes).toEqual(data);
  expect(requests).toBe(1);
});
