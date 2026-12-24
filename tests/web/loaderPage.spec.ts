import type { Page } from '@playwright/test';
import { devices } from '@playwright/test';
import { expect, test } from './fixtures';
import { FEWEST_COLOURS } from './lampwardenSteps';
import { captureCanvas, colourCount, decodePng } from './pngPixels';

const LOADER = '/build/index.html';

// Use the same game canvas size as the test page on software graphics.
const GAME_VIEWPORT = { width: 640, height: 400 };

/** The content security policy of the Browser games HLDD. */
const POLICY =
  "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'";

/** Waits for this number of animation frames. */
const waitFrames = (page: Page, frames: number): Promise<void> =>
  page.evaluate(
    (count) =>
      new Promise<void>((resolve) => {
        const next = (left: number) => {
          if (left === 0) {
            resolve();
          } else {
            requestAnimationFrame(() => next(left - 1));
          }
        };
        next(count);
      }),
    frames,
  );

const playButton = (page: Page) => page.getByRole('button', { name: 'Play' });
const reloadButton = (page: Page) => page.getByRole('button', { name: 'Reload' });
/** The row of the light action in the controls table, with its label from phi.toml. */
const lightRow = (page: Page) =>
  page.getByRole('row', { name: 'Hold to light a lamp Space South button' });
const screenshot = (page: Page) => page.getByRole('img', { name: 'A picture from Lampwarden' });

/** Fails if the screenshot did not load, because a broken image is also visible. */
const expectScreenshot = async (page: Page): Promise<void> => {
  await expect(screenshot(page)).toBeVisible();
  await expect
    .poll(() => screenshot(page).evaluate((image: HTMLImageElement) => image.naturalWidth))
    .toBeGreaterThan(0);
};

/** Fails if the page is wider than the window, so that the player must scroll to the side. */
const expectNoSideScroll = async (page: Page): Promise<void> => {
  const [content, window] = await page.evaluate(() => [
    document.documentElement.scrollWidth,
    document.documentElement.clientWidth,
  ]);
  expect(content).toBeLessThanOrEqual(window);
};

/**
 * Sets the game viewport and counts script steps. The engine reads the step function once,
 * so the counter must be installed before the bundle loads.
 */
const prepareGamePage = async (page: Page): Promise<void> => {
  await page.setViewportSize(GAME_VIEWPORT);
  await page.addInitScript(() => {
    const globals = globalThis as unknown as { steps: number };
    globals.steps = 0;
    // Until the bundle sets its step function, the global stays undefined, as without this script.
    let countedStep: ((payload: string) => string) | undefined;
    Object.defineProperty(globalThis, '__phiStep', {
      configurable: true,
      get: () => countedStep,
      set: (bundleStep: (payload: string) => string) => {
        countedStep = (payload) => {
          globals.steps += 1;
          return bundleStep(payload);
        };
      },
    });
  });
};

/** Waits for a second script step, which shows that the frame loop goes on after the first. */
const expectGameRuns = (page: Page): Promise<void> =>
  expect
    .poll(() => page.evaluate(() => (globalThis as unknown as { steps: number }).steps), {
      timeout: 30_000,
    })
    .toBeGreaterThan(1);

/** Selects Play, and waits until the game runs. */
const playLampwarden = async (page: Page): Promise<void> => {
  await prepareGamePage(page);
  await page.goto(LOADER);
  await playButton(page).click();
  await expectGameRuns(page);
};

test('before Play, the page shows the screenshot, Play and the controls, and loads no engine file', async ({
  page,
}) => {
  const requested: string[] = [];
  page.on('request', (request) => requested.push(new URL(request.url()).pathname));

  await page.goto(LOADER);

  await expect(page.getByRole('heading', { name: 'Lampwarden' })).toBeVisible();
  await expectScreenshot(page);
  await expect(playButton(page)).toBeVisible();
  await expect(lightRow(page)).toBeVisible();
  await expect(page.locator('meta[http-equiv="Content-Security-Policy"]')).toHaveAttribute(
    'content',
    POLICY,
  );
  await page.waitForLoadState('networkidle');
  expect(requested.sort()).toEqual([
    '/build/index.html',
    '/build/loader.css',
    '/build/loader.js',
    '/build/render-level.js',
    '/build/screenshot.webp',
  ]);
});

test('a Linux player can save the WebGPU setting', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'userAgent', { value: 'Mozilla/5.0 (X11; Linux x86_64)' });
  });
  await page.goto(LOADER);
  const webGpu = page.getByRole('checkbox', { name: 'Enable WebGPU' });
  await expect(webGpu).toBeVisible();
  await expect(webGpu).not.toBeChecked();

  await webGpu.check();
  await page.reload();
  await expect(webGpu).toBeChecked();

  await webGpu.uncheck();
  await page.reload();
  await expect(webGpu).not.toBeChecked();
});

test('a lower render cap hides the WebGPU setting on Linux', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'userAgent', { value: 'Mozilla/5.0 (X11; Linux x86_64)' });
  });
  await page.goto(`${LOADER}?level=standard`);
  await expect(playButton(page)).toBeVisible();
  await expect(page.getByRole('checkbox', { name: 'Enable WebGPU' })).toBeHidden();
});

test('the packaged Basic setting selects Basic before downloading an engine', async ({ page }) => {
  await page.route('**/build/index.html*', async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    await route.fulfill({
      response,
      body: body.replace('data-render-level="auto"', 'data-render-level="basic"'),
    });
  });
  const manifests: string[] = [];
  await page.route('**/build/game/phi.toml', async (route) => {
    const response = await route.fetch();
    const manifest = await response.text();
    manifests.push(manifest);
    // Lampwarden has a render table for its view layers, and TOML does not allow a second one.
    await route.fulfill({
      response,
      body: manifest.replace('\n[render]\n', '\n[render]\nlevel = "basic"\n'),
    });
  });
  const requested: string[] = [];
  page.on('request', (request) => {
    const path = new URL(request.url()).pathname;
    if (path.endsWith('.wasm')) requested.push(path);
  });
  await prepareGamePage(page);
  await page.goto(`${LOADER}?play&level=standard`);

  await expect
    .poll(() => manifests.length, { message: 'the loader did not read phi.toml' })
    .toBeGreaterThan(0);
  expect(manifests[0], 'the phi.toml of the game has no [render] table for the level').toContain(
    '\n[render]\n',
  );
  await expectGameRuns(page);
  expect(requested).toEqual(['/build/basic/phi_web_bg.wasm']);
});

test('the loader displays a Standard frame', async ({ page }) => {
  const wasm: string[] = [];
  page.on('response', (response) => {
    const path = new URL(response.url()).pathname;
    if (path.endsWith('.wasm') && response.ok()) wasm.push(path);
  });
  await page.addInitScript(() => {
    const frames = globalThis as typeof globalThis & { freezeFrame: boolean };
    const request = window.requestAnimationFrame.bind(window);
    frames.freezeFrame = false;
    window.requestAnimationFrame = (callback) =>
      request((time) => {
        if (!frames.freezeFrame) callback(time);
      });
  });
  await prepareGamePage(page);
  await page.goto(`${LOADER}?play&level=standard`);
  await expectGameRuns(page);

  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused();
  // Keep the last complete frame so that the screenshot does not compete with software rendering.
  await page.evaluate(() => {
    (globalThis as typeof globalThis & { freezeFrame: boolean }).freezeFrame = true;
  });
  const picture = await decodePng(page, await captureCanvas(page));
  expect(colourCount(picture)).toBeGreaterThanOrEqual(FEWEST_COLOURS);
  expect(wasm).toEqual(['/build/phi_web_bg.wasm']);
});

test('with ?play in the URL, the game starts with no Play selection and the focus on the canvas', async ({
  page,
}) => {
  await prepareGamePage(page);

  await page.goto(`${LOADER}?play`);

  await expectGameRuns(page);
  await expect(page.getByRole('alert')).toBeHidden();
  await expect(page.locator('canvas')).toBeFocused();
});

test('with ?log=loud in the URL, the engine gives one warning with the log levels', async ({
  page,
}) => {
  await prepareGamePage(page);
  const warnings: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'warning' && message.text().includes('log level')) {
      warnings.push(message.text());
    }
  });

  await page.goto(`${LOADER}?play&log=loud`);

  await expectGameRuns(page);
  expect(warnings).toEqual([expect.stringContaining('warn, info, debug and trace')]);
});

test('Play shows the progress in bytes, and then the game starts with the focus on the canvas', async ({
  page,
  request,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'userAgent', { value: 'Test browser on Windows' });
    Object.defineProperty(navigator, 'gpu', {
      value: { requestAdapter: () => Promise.resolve({}) },
    });
  });
  const { files } = (await (await request.get('/build/files.json')).json()) as {
    files: { path: string; size: number; kind?: string }[];
  };
  // The loader downloads the engine, the scripts, phi.toml, and the scenes, prefabs and fonts.
  const loaded = files.filter(
    ({ path, kind }) =>
      path.startsWith('phi_web') ||
      ['game/phi.toml', 'game/shim.js', 'game/scripts.js'].includes(path) ||
      kind !== undefined,
  );
  const totalBytes = loaded.reduce((total, { size }) => total + size, 0);
  let release = () => {};
  const held = new Promise<void>((resolve) => {
    release = resolve;
  });
  const requested: string[] = [];
  page.on('request', (requestedFile) => requested.push(new URL(requestedFile.url()).pathname));
  // The engine file waits, so that the test can see the progress.
  await page.route('**/phi_web_bg.wasm', async (route) => {
    await held;
    await route.continue();
  });
  await prepareGamePage(page);
  await page.goto(`${LOADER}?level=standard`);

  await playButton(page).click();

  const progress = page.getByRole('progressbar', { name: 'Loading the game' });
  await expect(progress).toBeVisible();
  await expect(progress).toBeFocused();
  await expect(progress).toHaveAttribute('max', String(totalBytes));
  await expect(page.getByText(/^Loaded \d+(\.\d)? MB of \d+(\.\d)? MB$/)).toBeVisible();
  await expect(playButton(page)).toHaveCount(0);
  release();
  await expectGameRuns(page);
  const canvas = page.locator('canvas');
  await expect(progress).toBeHidden();
  await expect(page.getByRole('alert')).toBeHidden();
  await expect(canvas).toBeFocused();
  expect(requested).not.toContain('/build/full/phi_web.js');
  expect(requested).not.toContain('/build/full/phi_web_bg.wasm');
});

test('after Play, only the game keys and F3 lose their default action', async ({ page }) => {
  await playLampwarden(page);
  await page.evaluate(() => {
    const globals = globalThis as unknown as { prevented: Record<string, boolean> };
    globals.prevented = {};
    // The window gets each key after the canvas and its listeners.
    window.addEventListener('keydown', (event) => {
      globals.prevented[event.code] = event.defaultPrevented;
    });
  });

  const canvas = page.locator('canvas');
  await canvas.focus();
  // Lampwarden moves with the arrow keys and lights a lamp with Space.
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Space');
  await page.keyboard.press('PageDown');
  await page.keyboard.press('F3');
  await expect(canvas).toBeFocused();
  await page.keyboard.press('Tab');

  const prevented = await page.evaluate(
    () => (globalThis as unknown as { prevented: Record<string, boolean> }).prevented,
  );
  expect(prevented).toEqual({
    ArrowDown: true,
    Space: true,
    PageDown: false,
    F3: true,
    Tab: false,
  });
  await expect(canvas).not.toBeFocused();
});

test('a missing file shows its path and a Reload button, and Reload opens the page again', async ({
  page,
  pageErrors,
}) => {
  await page.route('**/game/scenes/main.scn', (route) => route.fulfill({ status: 404 }));
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game file is missing');
  await expect(alert).toContainText('game/scenes/main.scn');
  await expect(reloadButton(page)).toBeFocused();
  await expectScreenshot(page);
  // The browser writes each failed download to the console.
  expect(pageErrors).toEqual([expect.stringContaining('404')]);
  pageErrors.splice(0);

  await page.unroute('**/game/scenes/main.scn');
  await reloadButton(page).click();
  await expect(playButton(page)).toBeVisible();
});

test('a script that throws shows its message and a Reload button over the last frame', async ({
  page,
  pageErrors,
}) => {
  await page.setViewportSize(GAME_VIEWPORT);
  await page.route('**/game/scripts.js', async (route) => {
    const response = await route.fetch();
    // The game runs for some steps before the error, so that it has a last frame.
    const throwLater = `
      {
        const step = globalThis.__phiStep;
        let steps = 0;
        globalThis.__phiStep = (payload) => {
          steps += 1;
          if (steps > 30) {
            throw new Error('the test script failed');
          }
          return step(payload);
        };
      }`;
    await route.fulfill({ response, body: `${await response.text()}\n${throwLater}` });
  });
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game script stopped', { timeout: 30_000 });
  await expect(alert).toContainText('the test script failed');
  await expect(reloadButton(page)).toBeVisible();
  await expect(page.locator('canvas')).toBeVisible();
  expect(pageErrors).toEqual([expect.stringContaining('the test script failed')]);
  pageErrors.splice(0);
});

test('a module-level function of the scripts that writes to a frozen value throws a TypeError', async ({
  page,
  pageErrors,
}) => {
  await page.route('**/game/scripts.js', async (route) => {
    const response = await route.fetch();
    // This code is at the top level of the bundle file, so it runs in the mode of the bundle.
    const writeFrozenValue = `
      const strictTestLimits = Object.freeze({ speed: 1 });
      function changeStrictTestSpeed() {
        strictTestLimits.speed = 2;
      }
      changeStrictTestSpeed();`;
    await route.fulfill({ response, body: `${await response.text()}\n${writeFrozenValue}` });
  });
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game script stopped');
  await expect(alert).toContainText('TypeError');
  expect(pageErrors).toEqual([expect.stringContaining("read only property 'speed'")]);
  pageErrors.splice(0);
});

test('a script that throws when it loads shows the script error', async ({ page, pageErrors }) => {
  await page.route('**/game/scripts.js', async (route) => {
    const response = await route.fetch();
    const body = `${await response.text()}\nthrow new Error('the test script failed to load');`;
    await route.fulfill({ response, body });
  });
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game script stopped');
  await expect(alert).toContainText('the test script failed to load');
  await expect(reloadButton(page)).toBeFocused();
  expect(pageErrors).toEqual([expect.stringContaining('the test script failed to load')]);
  pageErrors.splice(0);
});

test('a files.json without the list of files shows the missing-file error', async ({ page }) => {
  await page.route('**/files.json', (route) => route.fulfill({ json: {} }));
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game file is missing');
  await expect(alert).toContainText('files.json');
});

test('a files.json that is not JSON shows the missing-file error', async ({ page }) => {
  await page.route('**/files.json', (route) =>
    route.fulfill({ contentType: 'text/html', body: '<html></html>' }),
  );
  await page.goto(LOADER);

  await playButton(page).click();

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('A game file is missing');
  await expect(alert).toContainText('files.json');
});

test('a browser without GPU graphics downloads only Basic and draws Lampwarden', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', { get: () => undefined });
    const { prototype } = HTMLCanvasElement;
    const getContext = Reflect.get(prototype, 'getContext') as (
      this: HTMLCanvasElement,
      type: string,
      options?: unknown,
    ) => RenderingContext | null;
    Reflect.set(
      prototype,
      'getContext',
      function getContextWithoutWebgl2(this: HTMLCanvasElement, type: string, options?: unknown) {
        return type === 'webgl2' ? null : getContext.call(this, type, options);
      },
    );
  });
  const artifacts: string[] = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.endsWith('.wasm')) artifacts.push(pathname);
  });
  await prepareGamePage(page);
  await page.goto(LOADER);
  await expect(playButton(page)).toBeVisible();
  await playButton(page).click();

  await expectGameRuns(page);
  await expect(page.getByRole('alert')).toBeHidden();
  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused();
  expect(
    await canvas.evaluate((element: HTMLCanvasElement) => {
      const context = element.getContext('2d');
      if (!context) return 0;
      const picture = context.getImageData(0, 0, element.width, element.height);
      return new Set(new Uint32Array(picture.data.buffer)).size;
    }),
  ).toBeGreaterThan(500);
  expect(artifacts).toEqual(['/build/basic/phi_web_bg.wasm']);
});

test('a render texture above the GPU limit stops startup with its name, size and the limit', async ({
  page,
}) => {
  // No GPU permits 65536 pixels on an axis, so the first frame cannot draw.
  await page.route('**/build/game/phi.toml', async (route) => {
    const response = await route.fetch();
    const manifest = `${await response.text()}\n[render_textures.huge]\nsize = [65536, 16]\n`;
    await route.fulfill({ response, body: manifest });
  });

  await page.goto(`${LOADER}?play&level=standard`);

  const alert = page.getByRole('alert');
  await expect(alert).toContainText('The engine stopped with an error');
  await expect(alert).toContainText(
    'render texture "huge" in phi.toml has size 65536 by 16, but this GPU permits at most',
  );
  await expect(alert).toContainText('pixels on each axis');
  await expect(reloadButton(page)).toBeFocused();
});

test('a failure on the first canvas frame stops startup with a graphics error', async ({
  page,
}) => {
  await prepareGamePage(page);
  await page.addInitScript(() => {
    const { prototype } = CanvasRenderingContext2D;
    const putImageData = Reflect.get<typeof prototype, 'putImageData'>(prototype, 'putImageData');
    prototype.putImageData = new Proxy(putImageData, {
      apply(original, context: CanvasRenderingContext2D, args: unknown[]) {
        if (
          context.canvas.id === 'game' &&
          document.body.dataset.loadingAtFirstFrame === undefined
        ) {
          document.body.dataset.loadingAtFirstFrame = String(
            document.getElementById('loading')?.hidden === false,
          );
          throw new DOMException('The first canvas frame failed.', 'InvalidStateError');
        }
        Reflect.apply(original, context, args);
      },
    });
  });

  await page.goto(`${LOADER}?play&level=basic`);

  await expect(page.locator('body')).toHaveAttribute('data-loading-at-first-frame', 'true');
  const alert = page.getByRole('alert');
  await expect(alert).toContainText('This browser could not start graphics');
  await expect(alert).toContainText('The first canvas frame failed.');
  await expect(reloadButton(page)).toBeFocused();
  expect(await page.evaluate(() => (globalThis as unknown as { steps: number }).steps)).toBe(0);
});

test('a Full startup failure uses a new canvas and falls back without reloading the game', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'gpu', {
      get: () => ({ requestAdapter: () => Promise.resolve({}) }),
    });
  });
  await page.route('**/full/phi_web.js', (route) =>
    route.fulfill({
      contentType: 'text/javascript',
      body: `
        export default async function init() {}
        export async function start(canvas) {
          canvas.getContext('2d');
          window.failedCanvas = canvas;
          throw Object.assign(new Error('adapter rejected the device'), { kind: 'no-graphics' });
        }
      `,
    }),
  );
  const requests: string[] = [];
  page.on('request', (request) => requests.push(new URL(request.url()).pathname));
  await prepareGamePage(page);

  await page.goto(`${LOADER}?play&level=full`);

  await expectGameRuns(page);
  await expect(page.getByRole('alert')).toBeHidden();
  await expect(page.locator('canvas')).toBeFocused();
  expect(
    await page.evaluate(
      () => 'failedCanvas' in window && window.failedCanvas !== document.querySelector('canvas'),
    ),
  ).toBe(true);
  expect(requests.filter((path) => path.endsWith('.wasm'))).toEqual([
    '/build/full/phi_web_bg.wasm',
    '/build/phi_web_bg.wasm',
  ]);
  expect(requests.filter((path) => path.endsWith('/game/scripts.js'))).toHaveLength(1);
});

test('with reduced motion, nothing on the page moves before Play', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(LOADER);
  await expect(playButton(page)).toBeVisible();
  await expectScreenshot(page);
  await screenshot(page).evaluate((image: HTMLImageElement) => image.decode());
  await page.waitForFunction(
    () => performance.getEntriesByName('first-contentful-paint').length > 0,
  );

  const before = await page.screenshot();
  await waitFrames(page, 30);
  const after = await page.screenshot();

  expect(await page.evaluate(() => document.getAnimations().length)).toBe(0);
  expect(after.equals(before), 'the page changed before Play').toBe(true);
});

test('a narrow page with a mouse shows the screenshot, Play and the controls', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await page.goto(LOADER);

  await expectScreenshot(page);
  await expect(playButton(page)).toBeVisible();
  await expect(lightRow(page)).toBeVisible();
  await expectNoSideScroll(page);
});

test.describe('on a phone', () => {
  const phone = devices['Pixel 7'];
  test.use({ viewport: phone.viewport, hasTouch: true, isMobile: true });

  test('the page shows the screenshot, says that the game needs a keyboard or a gamepad, and has no Play', async ({
    page,
  }) => {
    await page.goto(LOADER);

    await expectScreenshot(page);
    await expect(page.getByText('This game needs a keyboard or a gamepad.')).toBeVisible();
    await expect(playButton(page)).toHaveCount(0);
    await expectNoSideScroll(page);
  });

  test('with ?play in the URL, the page still says that the game needs a keyboard or a gamepad, and loads no engine file', async ({
    page,
  }) => {
    const requested: string[] = [];
    page.on('request', (request) => requested.push(new URL(request.url()).pathname));

    await page.goto(`${LOADER}?play`);

    await expect(page.getByText('This game needs a keyboard or a gamepad.')).toBeVisible();
    await page.waitForLoadState('networkidle');
    expect(requested.filter((path) => path.includes('phi_web'))).toEqual([]);
  });
});
