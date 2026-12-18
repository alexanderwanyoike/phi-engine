import { describeOption } from '../runtime/describeOption';
import { unknownOption } from '../runtime/unknownOption';
import type { EmitterPatch } from './EmitterPatch';
import {
  article,
  boolValue,
  curveValue,
  gradientValue,
  lifeValue,
  list,
  numberValue,
  oneOf,
  pathValue,
  rangeValue,
  vectorValue,
  type ValueReader,
} from './particleValues';

function snakeCase(key: string): string {
  return key.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

function isObject(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function readFields(
  value: Record<string, unknown>,
  readers: Readonly<Record<string, ValueReader>>,
  prefix: string,
  call: string,
): Record<string, unknown> {
  const known = Object.keys(readers).map((field) => `${prefix}${field}`);
  const wire: Record<string, unknown> = {};
  for (const [key, item] of Object.entries(value)) {
    if (!Object.hasOwn(readers, key))
      throw unknownOption(call, `${prefix}${key}`, known, '{ rate: 20 }');
    wire[snakeCase(key)] = readers[key](item, `${prefix}${key}`, call);
  }
  return wire;
}

function structValue(
  readers: Readonly<Record<string, ValueReader>>,
  needed: readonly string[],
  example: string,
): ValueReader {
  return (value, field, call) => {
    const missing = isObject(value) ? needed.find((key) => value[key] === undefined) : null;
    if (!isObject(value) || missing !== undefined) {
      throw new TypeError(
        `${call} needs ${article(field)} ${field} such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    return readFields(value, readers, `${field}.`, call);
  };
}

function kindValue(
  kinds: Readonly<Record<string, Readonly<Record<string, ValueReader>>>>,
  example: string,
  optional: readonly string[] = [],
): ValueReader {
  return (value, field, call) => {
    if (!isObject(value)) {
      throw new TypeError(
        `${call} needs ${article(field)} ${field} such as ${example}. It got ${describeOption(value)}.`,
      );
    }
    const { kind, ...fields } = value;
    if (typeof kind !== 'string' || !Object.hasOwn(kinds, kind)) {
      throw new TypeError(
        `${call} needs ${article(field)} ${field} kind of ${list(Object.keys(kinds))}. It got ${describeOption(kind)}.`,
      );
    }
    const readers = kinds[kind];
    const needed = Object.keys(readers).filter((key) => !optional.includes(key));
    const wire = structValue(readers, needed, example)(fields, field, call);
    return { kind, ...(wire as Record<string, unknown>) };
  };
}

const radius = numberValue({ min: 0 }, '0.5');

const burstsValue: ValueReader = (value, field, call) => {
  if (!Array.isArray(value)) {
    throw new TypeError(
      `${call} needs a list of { time, count } for ${field}, such as [{ time: 0, count: 24 }]. It got ${describeOption(value)}.`,
    );
  }
  const burst = structValue(
    { time: numberValue({ min: 0 }, '0'), count: numberValue({ min: 1, whole: true }, '24') },
    ['time', 'count'],
    '{ time: 0, count: 24 }',
  );
  return value.map((item, index) => burst(item, `${field}[${index}]`, call));
};

const readers: Readonly<Record<keyof EmitterPatch, ValueReader>> = {
  max: numberValue({ min: 1, max: 16384, whole: true }, '256'),
  rate: numberValue({ min: 0 }, '20'),
  ratePerUnit: numberValue({ min: 0 }, '4'),
  bursts: burstsValue,
  duration: numberValue({ above: 0 }, '1.5'),
  loop: boolValue,
  prewarm: numberValue({ min: 0, max: 10 }, '1'),
  lifetime: rangeValue({ above: 0 }, '[1.5, 2.5]'),
  emissionShape: kindValue(
    {
      point: {},
      sphere: { radius },
      sphere_surface: { radius },
      box: { extents: vectorValue(false, 'new Vector3(1, 1, 1)') },
      ring: { radius, thickness: numberValue({ min: 0 }, '0.1') },
    },
    "{ kind: 'sphere', radius: 0.5 }",
  ),
  axis: vectorValue(true, 'new Vector3(0, 0, 1)'),
  direction: vectorValue(true, 'new Vector3(0, 1, 0)'),
  spreadDegrees: numberValue({ min: 0, max: 180 }, '30'),
  speed: rangeValue({ min: 0 }, '[1, 2]'),
  inheritVelocity: numberValue({ min: 0, max: 1 }, '0.5'),
  gravity: vectorValue(false, 'new Vector3(0, -9.8, 0)'),
  drag: numberValue({ min: 0 }, '0.5'),
  radialAcceleration: numberValue({}, '2'),
  tangentialAcceleration: numberValue({}, '2'),
  size: lifeValue({ above: 0 }, '0.2'),
  rotationDegrees: rangeValue({}, '[0, 360]'),
  spinDegrees: lifeValue({}, '90'),
  color: gradientValue,
  alpha: curveValue({ min: 0, max: 1 }),
  emissive: numberValue({ min: 0 }, '2'),
  draw: kindValue(
    {
      billboard: {},
      velocity: { stretch: numberValue({ above: 0 }, '1') },
      flat: {},
      ribbon: {},
    },
    "{ kind: 'velocity', stretch: 0.5 }",
    ['stretch'],
  ),
  image: pathValue,
  shape: oneOf(['quad', 'circle', 'ring', 'diamond', 'triangle']),
  filter: oneOf(['smooth', 'pixelated']),
  flipbook: structValue(
    {
      columns: numberValue({ min: 1, whole: true }, '4'),
      rows: numberValue({ min: 1, whole: true }, '4'),
      frames: numberValue({ min: 1, whole: true }, '16'),
      fps: numberValue({ above: 0, max: 1000 }, '12'),
      startFrame: numberValue({ min: 0, whole: true }, '0'),
      randomStart: boolValue,
    },
    ['columns', 'rows'],
    '{ columns: 4, rows: 4 }',
  ),
  blend: oneOf(['add', 'alpha']),
  space: oneOf(['local', 'world']),
  softDistance: numberValue({ min: 0 }, '0.5'),
};

/** Where a patch is in a call, for the messages of `readEmitterPatch`. */
export interface PatchPlace {
  /** Goes before each field name, such as 'emitters.plume.'. */
  readonly prefix: string;
  /** Tells the script how to change `emitting` in place of the patch. */
  readonly emittingHint: string;
}

const SET_PLACE: PatchPlace = { prefix: '', emittingHint: 'Use emitter.emitting = false.' };

/**
 * Checks the forms and the ranges of each value for the call `call`, and gives the patch in the
 * form of an effect file. Rust checks the values again with the rules between fields.
 */
export function readEmitterPatch(
  patch: unknown,
  call: string,
  { prefix, emittingHint }: PatchPlace = SET_PLACE,
): Record<string, unknown> {
  if (!isObject(patch)) {
    throw new TypeError(
      `${call} needs options, such as { rate: 20 }. It got ${describeOption(patch)}.`,
    );
  }
  if (Object.hasOwn(patch, 'emitting')) {
    throw new TypeError(`${call} does not take '${prefix}emitting'. ${emittingHint}`);
  }
  return readFields(patch, readers, prefix, call);
}
