import { PhiRuntime } from './PhiRuntime';
import { PROTOCOL_VERSION } from './protocol';

export const runtime = new PhiRuntime();

// The Rust host finds the protocol version and the step function by these global names.
const defaultStep = (payloadJson: string): string => runtime.step(payloadJson);
const g = globalThis as Record<string, unknown>;
g.__phiProtocolVersion = PROTOCOL_VERSION;
g.__phiStep = defaultStep;
g.__phiDefaultStep = defaultStep;
g.__phiStepNative = (payload: unknown): unknown => runtime.stepNative(payload);
