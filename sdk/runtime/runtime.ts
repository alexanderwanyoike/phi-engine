import { PhiRuntime } from './PhiRuntime';

export const runtime = new PhiRuntime();

// The Rust host finds the step function by this global name.
(globalThis as Record<string, unknown>).__phiStep = (payloadJson: string): string =>
  runtime.step(payloadJson);
