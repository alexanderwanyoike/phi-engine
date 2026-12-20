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

/**
 * Checks that Chromium gives the SwiftShader fallback adapter. With `reportHardware`, the adapter
 * then reports hardware, because wgpu gives a fallback adapter the CPU device type and the engine
 * refuses a CPU adapter. A storage texture limit replaces the limit of the adapter.
 */
export const patchSwiftShaderAdapter = (
  page: Page,
  {
    reportHardware,
    storageTextureLimit,
  }: { reportHardware: boolean; storageTextureLimit?: number },
): Promise<void> =>
  page.evaluate(
    async ({ hardware, storageLimit }) => {
      interface Adapter {
        info: { isFallbackAdapter: boolean };
        limits: { maxStorageTexturesPerShaderStage: number };
      }
      const { gpu } = navigator as Navigator & {
        gpu?: {
          requestAdapter(options: { powerPreference: 'high-performance' }): Promise<Adapter | null>;
        };
      };
      if (!gpu) throw new Error('Chromium must provide WebGPU for this test.');
      const software = await gpu.requestAdapter({ powerPreference: 'high-performance' });
      if (!software?.info.isFallbackAdapter) {
        throw new Error('Chromium must provide a SwiftShader fallback adapter for this test.');
      }
      if (hardware) {
        const infoPrototype = Object.getPrototypeOf(software.info) as object;
        Object.defineProperty(infoPrototype, 'isFallbackAdapter', { value: false });
      }
      if (storageLimit !== undefined) {
        Object.defineProperty(
          Object.getPrototypeOf(software.limits) as object,
          'maxStorageTexturesPerShaderStage',
          { value: storageLimit },
        );
      }
    },
    { hardware: reportHardware, storageLimit: storageTextureLimit },
  );

/** Lets the loader start Full on SwiftShader, which is a fallback adapter. */
export const permitFullProbe = async (
  page: Page,
  startupAdapter: StartupAdapter = 'hardware-report',
  storageTextureLimit?: number,
): Promise<void> => {
  await patchSwiftShaderAdapter(page, {
    reportHardware: startupAdapter === 'hardware-report',
    storageTextureLimit,
  });
  await page.evaluate((startup) => {
    interface AdapterOptions {
      powerPreference: 'high-performance';
    }
    const { gpu } = navigator as Navigator & {
      gpu: { requestAdapter(options: AdapterOptions): Promise<unknown> };
    };
    const request = gpu.requestAdapter.bind(gpu);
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
  }, startupAdapter);
};
