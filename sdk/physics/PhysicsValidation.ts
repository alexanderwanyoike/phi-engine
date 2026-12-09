type NumberRange = 'finite' | 'nonnegative' | 'positive';

export function physicsNumber(
  value: number,
  field: string,
  range: NumberRange = 'nonnegative',
): number {
  const rounded = typeof value === 'number' ? Math.fround(value) : Number.NaN;
  if (
    typeof value !== 'number' ||
    !Number.isFinite(rounded) ||
    (range === 'nonnegative' && value < 0) ||
    (range === 'positive' && !(rounded > 0))
  ) {
    const requirements = {
      finite: 'a finite number',
      positive: 'a finite positive number',
      nonnegative: 'a finite number of 0 or more',
    };
    const requirement = requirements[range];
    throw new RangeError(`${field} needs ${requirement}, such as 0.5. It got ${String(value)}.`);
  }
  return value;
}

export function characterFloorAngle(value: number, field: string): number {
  physicsNumber(value, field);
  if (Math.fround(value) > Math.fround(Math.PI / 2)) {
    throw new RangeError(
      `${field} needs an angle from 0 to Math.PI / 2, such as Math.PI / 4. It got ${value}.`,
    );
  }
  return value;
}

export function physicsVector2(
  value: Readonly<{ x: number; y: number }>,
  field: string,
  range: NumberRange,
): void {
  physicsNumber(value.x, `${field}.x`, range);
  physicsNumber(value.y, `${field}.y`, range);
}

export function physicsVector3(
  value: Readonly<{ x: number; y: number; z: number }>,
  field: string,
  range: NumberRange,
): void {
  physicsVector2(value, field, range);
  physicsNumber(value.z, `${field}.z`, range);
}
