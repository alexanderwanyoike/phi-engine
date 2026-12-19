import type { Page } from '@playwright/test';

/** The adapter that the Full engine gets after the probe of the loader. */
export type StartupAdapter = 'hardware-report' | 'held-fallback';

/** The adapter request that a test holds until it releases it. */
export interface HeldAdapterGlobals {
  heldAdapter?: { requested: boolean; release: () => void };
}

/** Chromium options that give WebGPU and WebGL2 on SwiftShader. */
export const swiftShaderLaunchOptions = {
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
};

/** Lets the loader start Full on SwiftShader, which is a fallback adapter. */
export const permitFullProbe = (
  page: Page,
  startupAdapter: StartupAdapter = 'hardware-report',
  storageTextureLimit?: number,
): Promise<void> =>
  page.evaluate(
    async ({ startup, storageLimit }) => {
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
        Object.defineProperty(
          Object.getPrototypeOf(software.limits) as object,
          'maxStorageTexturesPerShaderStage',
          { value: storageLimit },
        );
      }
      const globals = globalThis as typeof globalThis & HeldAdapterGlobals;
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
    },
    { startup: startupAdapter, storageLimit: storageTextureLimit },
  );
