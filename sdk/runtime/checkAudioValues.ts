import { isFiniteF32 } from './isFiniteF32';

/**
 * Refuses a value that Rust cannot keep as an f32 of 0 or more. `kind` names the value, such as
 * `a fade time`, and `unit` comes after the 0, such as ` seconds`.
 */
function checkAudioNumber(
  call: string,
  kind: string,
  unit: string,
  value: unknown,
  example: number,
): asserts value is number {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) {
    throw new RangeError(
      `${call} needs ${kind} of 0${unit} or more, such as ${example}. It got ${String(value)}.`,
    );
  }
  if (!isFiniteF32(value)) {
    throw new RangeError(
      `${call} needs ${kind} that fits in a 32-bit float, such as ${example}. It got ${value}.`,
    );
  }
}

export function checkVolume(
  call: string,
  value: unknown,
  example: number,
): asserts value is number {
  checkAudioNumber(call, 'a volume', '', value, example);
}

export function checkSeconds(
  call: string,
  kind: string,
  value: unknown,
  example: number,
): asserts value is number {
  checkAudioNumber(call, kind, ' seconds', value, example);
}

/** Checks the arguments of a `fadeTo` call, and gives the fade time. */
export function checkFade(call: string, volume: unknown, options: unknown): number {
  checkVolume(call, volume, 0.5);
  const seconds =
    typeof options === 'object' && options !== null && 'seconds' in options
      ? options.seconds
      : undefined;
  checkSeconds(call, 'a time', seconds, 0.5);
  return seconds;
}
