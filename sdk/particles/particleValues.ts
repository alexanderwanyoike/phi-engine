import { Color } from '../math/Color';
import { Vector3 } from '../math/Vector3';
import { describeOption } from '../runtime/describeOption';
import { isFiniteF32 } from '../runtime/isFiniteF32';

/** Reads one value of a call and gives it in the form of an effect file. */
export type ValueReader = (value: unknown, field: string, call: string) => unknown;

/** The limits of a number. `above` is a lower limit that the number must pass. */
export interface NumberLimits {
  readonly min?: number;
  readonly above?: number;
  readonly max?: number;
  readonly whole?: boolean;
}

export function article(word: string): string {
  return /^[aeiou]/i.test(word) ? 'an' : 'a';
}

export function isF32(value: unknown): value is number {
  return typeof value === 'number' && isFiniteF32(value);
}

function limitText({ min, above, max }: NumberLimits): string {
  if (min !== undefined && max !== undefined) return `from ${min} to ${max}`;
  if (above !== undefined && max !== undefined) return `of more than ${above} and at most ${max}`;
  if (above !== undefined) return `of more than ${above}`;
  if (min !== undefined) return `of ${min} or more`;
  return 'that fits in a 32-bit float';
}

function checkLimits(value: number, field: string, limits: NumberLimits, call: string): void {
  const { min, above, max, whole } = limits;
  const fits =
    (min === undefined || value >= min) &&
    (above === undefined || value > above) &&
    (max === undefined || value <= max) &&
    (!whole || Number.isInteger(value));
  if (fits) return;
  const name = whole ? `whole ${field}` : field;
  throw new RangeError(
    `${call} needs ${article(name)} ${name} ${limitText(limits)}. It got ${value}.`,
  );
}

export function numberValue(limits: NumberLimits, example: string): ValueReader {
  return (value, field, call) => {
    if (!isF32(value)) {
      throw new TypeError(
        `${call} needs a number for ${field}, such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    checkLimits(value, field, limits, call);
    return value;
  };
}

export function rangeValue(limits: NumberLimits, example: string): ValueReader {
  return (value, field, call) => {
    const pair = Array.isArray(value) && value.length === 2 && value.every(isF32);
    if (!pair && !isF32(value)) {
      throw new TypeError(
        `${call} needs a number or [min, max] for ${field}, such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    const [low, high] = pair ? (value as [number, number]) : [value as number, value as number];
    checkLimits(low, field, limits, call);
    checkLimits(high, field, limits, call);
    if (low > high) {
      throw new RangeError(
        `${call} needs ${article(field)} ${field} with min at most max, such as [1, 2]. It got [${low}, ${high}].`,
      );
    }
    return value;
  };
}

export function curveValue(limits: NumberLimits): ValueReader {
  return (value, field, call) => {
    const keys =
      Array.isArray(value) &&
      value.length > 0 &&
      value.every((key) => Array.isArray(key) && key.length === 2 && key.every(isF32));
    if (!keys) {
      throw new TypeError(
        `${call} needs [t, value] keys for ${field}, such as [[0, 1], [1, 0]]. It got ${describeOption(value)}.`,
      );
    }
    let last = 0;
    for (const [t, key] of value as [number, number][]) {
      if (t < last || t > 1) {
        throw new RangeError(
          `${call} needs the t of each ${field} key from 0 to 1 in order. It got ${t}.`,
        );
      }
      last = t;
      checkLimits(key, field, limits, call);
    }
    return value as unknown;
  };
}

export function lifeValue(limits: NumberLimits, example: string): ValueReader {
  const range = rangeValue(limits, example);
  const curve = curveValue({});
  return (value, field, call) => {
    if (value === null || typeof value !== 'object' || Array.isArray(value)) {
      return range(value, field, call);
    }
    const { start, curve: keys, ...rest } = value as Record<string, unknown>;
    const unknown = Object.keys(rest)[0];
    if (unknown !== undefined || start === undefined || keys === undefined) {
      throw new TypeError(
        `${call} needs a number, [min, max] or { start, curve } for ${field}, such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    return {
      start: range(start, `${field}.start`, call),
      curve: curve(keys, `${field}.curve`, call),
    };
  };
}

/** Refuses a colour that an effect file refuses, at the call `call`. */
export function colorValue(
  call: string,
  value: unknown,
  field: string,
): [number, number, number, number] {
  if (!(value instanceof Color)) {
    throw new TypeError(
      `${call} needs a Color for ${field}, such as new Color(1, 0.5, 0.2, 1). It got ${describeOption(value)}.`,
    );
  }
  const { r, g, b, a } = value;
  const fits = [r, g, b].every((part) => isF32(part) && part >= 0) && a >= 0 && a <= 1;
  if (!fits) {
    throw new RangeError(
      `${call} needs ${article(field)} ${field} with r, g and b of 0 or more and a from 0 to 1, such as new Color(1, 0.5, 0.2, 1). It got (${r}, ${g}, ${b}, ${a}).`,
    );
  }
  return [r, g, b, a];
}

export const gradientValue: ValueReader = (value, field, call) => {
  if (!Array.isArray(value)) return colorValue(call, value, field);
  const keys = value.length > 0 && value.every((key) => Array.isArray(key) && key.length === 2);
  if (!keys) {
    throw new TypeError(
      `${call} needs a Color or [t, Color] keys for ${field}, such as new Color(1, 0.5, 0.2, 1). It got ${describeOption(value)}.`,
    );
  }
  curveValue({})(
    (value as [unknown, unknown][]).map(([t]) => [t, 0]),
    field,
    call,
  );
  return (value as [number, unknown][]).map(([t, color]) => [t, colorValue(call, color, field)]);
};

export function vectorValue(notZero: boolean, example: string): ValueReader {
  return (value, field, call) => {
    if (!(value instanceof Vector3)) {
      throw new TypeError(
        `${call} needs a Vector3 for ${field}, such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    const { x, y, z } = value;
    if (![x, y, z].every(isF32)) {
      throw new RangeError(`${call} needs a finite ${field}. It got (${x}, ${y}, ${z}).`);
    }
    if (notZero && x === 0 && y === 0 && z === 0) {
      throw new RangeError(
        `${call} needs ${article(field)} ${field} that is not zero. It got (${x}, ${y}, ${z}).`,
      );
    }
    return [x, y, z];
  };
}

export function list(values: readonly string[]): string {
  return `${values.slice(0, -1).join(', ')} or ${values[values.length - 1]}`;
}

export function oneOf(values: readonly string[]): ValueReader {
  return (value, field, call) => {
    if (typeof value === 'string' && values.includes(value)) return value;
    throw new TypeError(
      `${call} needs ${article(field)} ${field} of ${list(values)}. It got ${describeOption(value)}.`,
    );
  };
}

export const boolValue: ValueReader = (value, field, call) => {
  if (typeof value === 'boolean') return value;
  throw new TypeError(`${call} needs true or false for ${field}. It got ${describeOption(value)}.`);
};

export const pathValue: ValueReader = (value, field, call) => {
  if (typeof value === 'string' && value.length > 0) return value;
  throw new TypeError(
    `${call} needs an image path for ${field}, such as 'assets/images/smoke.png'. It got ${describeOption(value)}.`,
  );
};
