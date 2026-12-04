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
}

test.skip(process.platform !== 'linux', 'This WebGPU test uses SwiftShader on Linux.');
test.use({
  launchOptions: {
    args: [
      '--enable-unsafe-webgpu',
      '--enable-unsafe-swiftshader',
      '--use-webgpu-adapter=swiftshader',
      '--use-angle=swiftshader',
      '--use-gpu-in-tests',
      '--disable-vulkan-surface',
    ],
  },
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

  await page.evaluate(async () => {
    const globals = globalThis as typeof globalThis & BrowserGlobals;
    const { gpu } = navigator as Navigator & {
      gpu?: { requestAdapter(options: { powerPreference: 'high-performance' }): Promise<unknown> };
    };
    const prototype = globals.GPUCanvasContext?.prototype;
    if (!prototype || !(await gpu?.requestAdapter({ powerPreference: 'high-performance' }))) {
      throw new Error('Chromium must provide a WebGPU adapter for this test.');
    }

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
