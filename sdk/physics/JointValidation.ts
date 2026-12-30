import { describeOption } from '../runtime/describeOption';
import type { JointKind, JointLimits } from './JointOptions';

/** The fields that not each kind has, with their names in a scene file for the errors. */
const fileFields = {
  axis: 'axis',
  limitsDegrees: 'limits_degrees',
  limits: 'limits',
  swingDegrees: 'swing_degrees',
  twistDegrees: 'twist_degrees',
} as const;

export type JointKindField = keyof typeof fileFields;

const ownFields: Record<JointKind, readonly JointKindField[]> = {
  fixed: [],
  hinge: ['axis', 'limitsDegrees'],
  ball: ['axis', 'swingDegrees', 'twistDegrees'],
  slider: ['axis', 'limits'],
};

export const kindNames: Record<JointKind, string> = {
  fixed: 'a fixed joint',
  hinge: 'a hinge',
  ball: 'a ball',
  slider: 'a slider',
};

export function checkJointKind<K extends JointKind>(
  kind: K | undefined,
  className: string,
): asserts kind is K {
  if (typeof kind === 'string' && Object.hasOwn(ownFields, kind)) return;
  throw new RangeError(
    `${className}.kind needs 'fixed', 'hinge', 'ball' or 'slider'. It got ${describeOption(kind)}.`,
  );
}

export function checkKindHasField(kind: JointKind, field: JointKindField, className: string): void {
  if (ownFields[kind].includes(field)) return;
  throw new RangeError(`${className}.${field}: ${kindNames[kind]} has no ${fileFields[field]}.`);
}

function describeLimits(value: unknown): string {
  return Array.isArray(value) ? `[${value.join(', ')}]` : describeOption(value);
}

/** The limits as a pair of numbers with the smaller one first. Rust compares them as `f32`. */
function isPair(value: unknown): value is JointLimits {
  return (
    Array.isArray(value) &&
    value.length === 2 &&
    value.every((limit) => typeof limit === 'number' && Number.isFinite(Math.fround(limit))) &&
    Math.fround(Number(value[0])) < Math.fround(Number(value[1]))
  );
}

export function jointAngles(value: unknown, field: string): JointLimits {
  if (isPair(value) && Math.fround(value[0]) >= -180 && Math.fround(value[1]) <= 180) {
    return Object.freeze([value[0], value[1]] as const);
  }
  throw new RangeError(
    `${field} needs two angles from -180 to 180 with the smaller angle first, such as [-80, 10]. ` +
      `It got ${describeLimits(value)}.`,
  );
}

export function jointDistances(value: unknown, field: string): JointLimits {
  if (isPair(value)) return Object.freeze([value[0], value[1]] as const);
  throw new RangeError(
    `${field} needs two finite distances with the smaller distance first, such as [0, 1.5]. ` +
      `It got ${describeLimits(value)}.`,
  );
}

export function jointSwing(value: unknown, field: string): number {
  if (typeof value === 'number' && Math.fround(value) >= 1 && Math.fround(value) <= 180) {
    return value;
  }
  throw new RangeError(
    `${field} needs an angle from 1 to 180. For a joint that only twists, use a hinge. ` +
      `It got ${describeOption(value)}.`,
  );
}
