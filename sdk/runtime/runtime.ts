import { PhiRuntime } from './PhiRuntime';

export const runtime = new PhiRuntime();

// Expose the single runtime step bridge to the native QuickJS / WASM host.
(globalThis as Record<string, unknown>).__phiStep = (payloadJson: string): string =>
  runtime.step(payloadJson);
