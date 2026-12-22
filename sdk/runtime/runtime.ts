import { PhiRuntime } from './PhiRuntime';
import { PROTOCOL_VERSION } from './protocol';

export const runtime = new PhiRuntime();

// The Rust host finds the protocol version and the functions by these global names.
(globalThis as Record<string, unknown>).__phiProtocolVersion = PROTOCOL_VERSION;
(globalThis as Record<string, unknown>).__phiStep = (payloadJson: string): string =>
  runtime.step(payloadJson);
(globalThis as Record<string, unknown>).__phiTakeSaves = (): string => runtime.takeSaves();
