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
    const lampwarden = await window.phi.lampwarden();
    const files = { ...lampwarden, assets: [...lampwarden.assets, asset] };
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

test('a path absent from the asset list gives a missing-file error', async ({ page }) => {
  const path = 'assets/images/missing.png';
  await openTestPage(page, { hooks: true });
  const error = await page.evaluate(async (asset) => {
    const game = await window.phi.steppedLampwarden();
    try {
      await game.readAsset(asset);
      return null;
    } catch (thrown) {
      const { kind, message } = thrown as import('./testPage').GameError;
      return { kind, message };
    } finally {
      game.stop();
    }
  }, path);
  expect(error?.kind).toBe('missing-file');
  expect(error?.message).toContain(path);
});

test('the loader does not download unrequested files from the assets folder', async ({ page }) => {
  const paths = ['game/assets/data.scn', 'game/assets/data.pfb', 'game/assets/music.ogg'];
  await page.route('**/build/files.json', async (route) => {
    const response = await route.fetch();
    const list = (await response.json()) as { files: { path: string; size: number }[] };
    list.files.push(...paths.map((path) => ({ path, size: 1 })));
    await route.fulfill({ response, json: list });
  });
  const requested: string[] = [];
  await page.route('**/build/game/assets/**', (route) => {
    requested.push(route.request().url());
    return route.fulfill({ body: 'x' });
  });

  await page.goto('/build/index.html?level=standard');
  await page.getByRole('button', { name: 'Play' }).click();
  await expect(page.locator('canvas')).toBeFocused();
  await expect(page.getByRole('alert')).toBeHidden();
  expect(requested).toEqual([]);
});

test('the loader downloads an entry scene stored in assets', async ({ page, request }) => {
  const original = 'game/scenes/title.scn';
  const moved = 'game/assets/levels/title.scn';
  const scene = await (await request.get(`/build/${original}`)).text();
  const manifest = await (await request.get('/build/game/phi.toml')).text();

  await page.route('**/build/files.json', async (route) => {
    const response = await route.fetch();
    const list = (await response.json()) as {
      files: { path: string; size: number; kind?: string }[];
    };
    list.files.push({ path: moved, size: Buffer.byteLength(scene), kind: 'scene' });
    await route.fulfill({ response, json: list });
  });
  await page.route('**/build/game/phi.toml', (route) =>
    route.fulfill({ body: manifest.replace('scenes/title.scn', 'assets/levels/title.scn') }),
  );
  await page.route(`**/build/${moved}`, (route) => route.fulfill({ body: scene }));

  await page.goto('/build/index.html?level=standard');
  await page.getByRole('button', { name: 'Play' }).click();
  await expect(page.getByRole('alert')).toBeHidden();
  await expect(page.locator('canvas')).toBeFocused();
});
