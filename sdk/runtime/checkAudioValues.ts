import { isFiniteF32 } from './isFiniteF32';

/** Quotes a string, so that '0.5' does not look like the number 0.5. */
export function describe(value: unknown): string {
  return typeof value === 'string' ? JSON.stringify(value) : String(value);
}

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
      `${call} needs ${kind} of 0${unit} or more, such as ${example}. It got ${describe(value)}.`,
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

/** A JavaScript game can give a number where the options object goes. */
function checkOptions(
  call: string,
  options: unknown,
  kind: string,
  field: string,
  example: number,
): asserts options is object {
  if (typeof options !== 'object' || options === null) {
    throw new TypeError(
      `${call} needs ${kind} in { ${field} }, such as { ${field}: ${example} }. It got ${describe(options)}.`,
    );
  }
}

/** Checks the arguments of a `fadeTo` call, and gives the fade time. */
export function checkFade(call: string, volume: unknown, options: unknown): number {
  checkVolume(call, volume, 0.5);
  checkOptions(call, options, 'the time', 'seconds', 0.5);
  const seconds = 'seconds' in options ? options.seconds : undefined;
  checkSeconds(call, 'a time', seconds, 0.5);
  return seconds;
}

/** Checks the options of a stop, and gives the fade time. No options mean no fade. */
export function checkStop(call: string, options: unknown): number {
  if (options === undefined) return 0;
  checkOptions(call, options, 'the fade time', 'fadeSeconds', 1);
  const fadeSeconds = 'fadeSeconds' in options ? options.fadeSeconds : undefined;
  if (fadeSeconds === undefined) return 0;
  checkSeconds(call, 'a fade time', fadeSeconds, 1);
  return fadeSeconds;
}
