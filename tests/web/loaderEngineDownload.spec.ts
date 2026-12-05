import { expect, test } from './fixtures';

test('the loader cancels the Full WASM request when its bindings fail and starts Standard', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', {
      value: { requestAdapter: () => Promise.resolve({}) },
    });
  });
  const requested: string[] = [];
  const fullWasmFailures: string[] = [];
  const warnings: string[] = [];
  page.on('request', (request) => requested.push(new URL(request.url()).pathname));
  page.on('requestfailed', (request) => {
    if (new URL(request.url()).pathname === '/build/full/phi_web_bg.wasm') {
      fullWasmFailures.push(request.failure()?.errorText ?? '');
    }
  });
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
  const standardWasm = page.waitForRequest('**/build/phi_web_bg.wasm');

  try {
    await page.goto('/build/index.html?play&level=full');

    await standardWasm;
    await expect.poll(() => fullWasmFailures).toEqual(['net::ERR_ABORTED']);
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

test('Full bindings that arrive late cannot change the Standard download progress', async ({
  page,
  request,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', {
      value: { requestAdapter: () => Promise.resolve({}) },
    });
    const fetchFile = window.fetch.bind(window);
    window.fetch = (input, init) =>
      input === 'full/phi_web_bg.wasm'
        ? Promise.reject(new TypeError('The Full WASM could not load.'))
        : fetchFile(input, init);
  });

  const { files } = (await (await request.get('/build/files.json')).json()) as {
    files: { path: string; size: number }[];
  };
  const loadedBytes = files
    .filter(
      ({ path }) =>
        path === 'phi_web.js' ||
        ['game/phi.toml', 'game/shim.js', 'game/scripts.js'].includes(path) ||
        (path.startsWith('game/') && path.endsWith('.scene.json')),
    )
    .reduce((total, { size }) => total + size, 0);

  let releaseFullBindings = () => {};
  const fullBindingsReady = new Promise<void>((resolve) => {
    releaseFullBindings = resolve;
  });
  await page.route('**/full/phi_web.js', async (route) => {
    const response = await route.fetch();
    const bindings = await response.text();
    await fullBindingsReady;
    await route.fulfill({
      response,
      body: `${bindings}\ndocument.body.dataset.fullBindingsLoaded = 'true';`,
    });
  });

  let finish = () => {};
  const finished = new Promise<void>((resolve) => {
    finish = resolve;
  });
  await page.route('**/build/phi_web_bg.wasm', () => finished);
  try {
    await page.goto('/build/index.html?play&level=full');

    const progress = page.getByRole('progressbar', { name: 'Loading the game' });
    await expect(progress).toHaveAttribute('value', String(loadedBytes));
    releaseFullBindings();
    await expect(page.locator('body')).toHaveAttribute('data-full-bindings-loaded', 'true');
    expect(await progress.getAttribute('value')).toBe(String(loadedBytes));
  } finally {
    releaseFullBindings();
    finish();
  }
});
