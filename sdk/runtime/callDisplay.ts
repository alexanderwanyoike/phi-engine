import type { DisplayCommandWire } from './DisplayCommandWire';
import type { DisplayStateWire } from './DisplayWire';

interface CallError {
  readonly kind: 'error' | 'range';
  readonly message: string;
}

type Answer = { Ok: DisplayStateWire } | { Err: CallError };
type DisplayGlobal = typeof globalThis & { __phiDisplay: (command: string) => string };

/** Rust has all rules of the display, so it checks the command during the step. */
export function callDisplay(command: DisplayCommandWire): DisplayStateWire {
  const { __phiDisplay: call } = globalThis as DisplayGlobal;
  const answer = JSON.parse(call(JSON.stringify(command))) as Answer;
  if ('Ok' in answer) return answer.Ok;
  const { kind, message } = answer.Err;
  throw kind === 'range' ? new RangeError(message) : new Error(message);
}
