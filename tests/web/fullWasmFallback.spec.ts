import type { Page } from '@playwright/test';
import { expect, test } from './fixtures';

interface FallbackProbe {
  failedCanvas: HTMLCanvasElement | null;
  stepsAtFailure: number | null;
  steps: number;
  scriptRegistrations: number;
}

interface BrowserGlobals {
  GPUCanvasContext?: {
    prototype: {
      canvas: HTMLCanvasElement;
      getCurrentTexture(): unknown;
    };
  };
  fallbackProbe: FallbackProbe;
  heldAdapter?: { requested: boolean; release: () => void };
}

type StartupAdapter = 'hardware-report' | 'held-fallback';

test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
test.use({
  launchOptions: {
    args: [
      '--enable-unsafe-webgpu',
      '--enable-unsafe-swiftshader',
      '--use-webgpu-adapter=swiftshader',
      '--use-angle=swiftshader',
      '--use-gpu-in-tests',
      // SwiftShader needs Vulkan compositing to share WebGPU canvas textures in Chromium.
      // https://issues.chromium.org/issues/575926500
      '--use-vulkan=swiftshader',
      '--enable-features=Vulkan',
    ],
  },
});

const permitFullProbe = (
  page: Page,
  startupAdapter: StartupAdapter = 'hardware-report',
  storageTextureLimit?: number,
): Promise<void> =>
  page.evaluate(async ({ startup, storageLimit }) => {
    interface AdapterOptions {
      powerPreference: 'high-performance';
    }
    interface Adapter {
      info: { isFallbackAdapter: boolean };
      limits: { maxStorageTexturesPerShaderStage: number };
    }
    const { gpu } = navigator as Navigator & {
      gpu?: { requestAdapter(options: AdapterOptions): Promise<Adapter | null> };
    };
    if (!gpu) throw new Error('Chromium must provide WebGPU for this test.');
    const request = gpu.requestAdapter.bind(gpu);
    const software = await request({ powerPreference: 'high-performance' });
    if (!software?.info.isFallbackAdapter) {
      throw new Error('Chromium must provide a SwiftShader fallback adapter for this test.');
    }
    if (startup === 'hardware-report') {
      const infoPrototype = Object.getPrototypeOf(software.info) as object;
      // Exercise the engine with SwiftShader while simulating a hardware adapter report.
      Object.defineProperty(infoPrototype, 'isFallbackAdapter', { value: false });
    }
    if (storageLimit !== undefined) {
      Object.defineProperty(Object.getPrototypeOf(software.limits) as object, 'maxStorageTexturesPerShaderStage', { value: storageLimit });
    }
    const globals = globalThis as typeof globalThis & BrowserGlobals;
    const gate =
      startup === 'held-fallback'
        ? new Promise<void>((release) => {
            globals.heldAdapter = { requested: false, release };
          })
        : undefined;
    let isLoaderProbe = true;
    Object.defineProperty(gpu, 'requestAdapter', {
      value: (options: AdapterOptions) => {
        if (!isLoaderProbe) {
          if (gate && globals.heldAdapter) {
            globals.heldAdapter.requested = true;
            return gate.then(() => request(options));
          }
          return request(options);
        }
        isLoaderProbe = false;
        return Promise.resolve({ info: { isFallbackAdapter: false } });
      },
    });
  }, { startup: startupAdapter, storageLimit: storageTextureLimit });

/** Winit can focus the canvas before the loader finishes starting its renderer. */
const waitForLoaderStart = async (page: Page): Promise<void> => {
  await expect(page.getByRole('progressbar', { name: 'Loading the game' })).toBeHidden({
    timeout: 30_000,
  });
  await expect(page.getByRole('alert')).toBeHidden();
};

test('the saved Linux setting starts the packaged Full engine', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'userAgent', { value: 'Mozilla/5.0 (X11; Linux x86_64)' });
  });
  const wasm: string[] = [];
  page.on('response', (response) => {
    const { pathname } = new URL(response.url());
    if (pathname.endsWith('.wasm') && response.ok()) wasm.push(pathname);
  });
  await page.goto('/build/index.html');
  await page.getByRole('checkbox', { name: 'Enable WebGPU' }).check();
  await page.reload();
  await permitFullProbe(page);
  await page.getByRole('button', { name: 'Play' }).click();
  await waitForLoaderStart(page);

  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  expect(
    await canvas.evaluate((element: HTMLCanvasElement) => {
      const getContext = Reflect.get(element, 'getContext') as (
        this: HTMLCanvasElement,
        kind: string,
      ) => unknown;
      return getContext.call(element, 'webgpu') !== null;
    }),
  ).toBe(true);
  await expect(page.getByRole('alert')).toBeHidden();
  expect(wasm).toEqual(['/build/full/phi_web_bg.wasm']);
});

test('Full starts with a four-storage-texture WebGPU adapter', async ({ page }) => {
  const wasm: string[] = [];
  page.on('response', (response) => {
    const { pathname } = new URL(response.url());
    if (pathname.endsWith('.wasm') && response.ok()) wasm.push(pathname);
  });
  await page.goto('/build/index.html?level=full');
  await permitFullProbe(page, 'hardware-report', 4);
  await page.getByRole('button', { name: 'Play' }).click();
  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  expect(
    await canvas.evaluate((element: HTMLCanvasElement) => {
      const getContext = Reflect.get(element, 'getContext') as (
        this: HTMLCanvasElement,
        kind: string,
      ) => unknown;
      return getContext.call(element, 'webgpu') !== null;
    }),
  ).toBe(true);
  await expect(page.getByRole('alert')).toBeHidden();
  expect(wasm).toEqual(['/build/full/phi_web_bg.wasm']);
});

test('the packaged Full engine rejects a fallback startup adapter', async ({ page }) => {
  const wasm: string[] = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.endsWith('.wasm')) wasm.push(pathname);
  });
  await page.goto('/build/index.html?level=full');
  await permitFullProbe(page, 'held-fallback');
  await page.getByRole('button', { name: 'Play' }).click();

  await page.waitForFunction(
    () => (globalThis as typeof globalThis & BrowserGlobals).heldAdapter?.requested,
  );
  await expect(page.getByRole('progressbar', { name: 'Loading the game' })).toBeVisible();
  await page.evaluate(() => {
    const { heldAdapter } = globalThis as typeof globalThis & BrowserGlobals;
    if (!heldAdapter) throw new Error('the Full startup adapter was not held');
    heldAdapter.release();
  });
  await waitForLoaderStart(page);

  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  expect(
    await canvas.evaluate((element: HTMLCanvasElement) => element.getContext('webgl2') !== null),
  ).toBe(true);
  expect(wasm).toEqual(['/build/full/phi_web_bg.wasm', '/build/phi_web_bg.wasm']);
});

test('a lost first WebGPU frame starts the packaged Standard engine in a new canvas', async ({
  page,
}) => {
  const wasm: { path: string; status: number }[] = [];
  page.on('response', (response) => {
    const { pathname } = new URL(response.url());
    if (pathname.endsWith('.wasm')) wasm.push({ path: pathname, status: response.status() });
  });
  const scripts: string[] = [];
  page.on('request', (request) => {
    const { pathname } = new URL(request.url());
    if (pathname.startsWith('/build/game/') && pathname.endsWith('.js')) scripts.push(pathname);
  });
  await page.goto('/build/index.html?level=full');

  await permitFullProbe(page);
  await page.evaluate(() => {
    if (storageLimit !== undefined) {
      Object.defineProperty(Object.getPrototypeOf(software.limits) as object, 'maxStorageTexturesPerShaderStage', { value: storageLimit });
    }
    const globals = globalThis as typeof globalThis & BrowserGlobals;
    const prototype = globals.GPUCanvasContext?.prototype;
    if (!prototype) throw new Error('Chromium must provide a WebGPU canvas for this test.');

    const probe: FallbackProbe = {
      failedCanvas: null,
      stepsAtFailure: null,
      steps: 0,
      scriptRegistrations: 0,
    };
    globals.fallbackProbe = probe;
    let step: ((payload: string) => string) | undefined;
    Object.defineProperty(globalThis, '__phiStep', {
      get: () => step,
      set: (bundleStep: (payload: string) => string) => {
        probe.scriptRegistrations += 1;
        step = (payload) => {
          probe.steps += 1;
          return bundleStep(payload);
        };
      },
    });

    const original = Reflect.get<typeof prototype, 'getCurrentTexture'>(
      prototype,
      'getCurrentTexture',
    );
    prototype.getCurrentTexture = function getCurrentTexture() {
      if (this.canvas.id === 'game' && probe.failedCanvas === null) {
        probe.failedCanvas = this.canvas;
        probe.stepsAtFailure = probe.steps;
        throw new DOMException('The first WebGPU canvas frame was lost.', 'InvalidStateError');
      }
      return original.call(this);
    };
  });

  await page.getByRole('button', { name: 'Play' }).click();
  await waitForLoaderStart(page);
  const canvas = page.locator('canvas');
  await expect(canvas).toBeFocused({ timeout: 30_000 });
  await page.waitForFunction(
    () => (globalThis as typeof globalThis & BrowserGlobals).fallbackProbe.steps > 1,
  );
  await expect(page.getByRole('alert')).toBeHidden();
  expect(
    await canvas.evaluate((element: HTMLCanvasElement) => {
      const { fallbackProbe } = globalThis as typeof globalThis & BrowserGlobals;
      return {
        oldCanvasDetached: fallbackProbe.failedCanvas?.isConnected === false,
        usesWebGl2: element.getContext('webgl2') !== null,
        stepsAtFailure: fallbackProbe.stepsAtFailure,
        scriptRegistrations: fallbackProbe.scriptRegistrations,
      };
    }),
  ).toEqual({
    oldCanvasDetached: true,
    usesWebGl2: true,
    stepsAtFailure: 0,
    scriptRegistrations: 1,
  });
  expect(wasm).toEqual([
    { path: '/build/full/phi_web_bg.wasm', status: 200 },
    { path: '/build/phi_web_bg.wasm', status: 200 },
  ]);
  expect(scripts.sort()).toEqual(['/build/game/scripts.js', '/build/game/shim.js']);
});
