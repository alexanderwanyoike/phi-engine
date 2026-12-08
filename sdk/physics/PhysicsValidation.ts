type NumberRange = 'finite' | 'nonnegative' | 'positive';

export function physicsNumber(
  value: number,
  field: string,
  range: NumberRange = 'nonnegative',
): number {
  const rounded = Math.fround(value);
  if (
    typeof value !== 'number' ||
    !Number.isFinite(rounded) ||
    (range === 'nonnegative' && rounded < 0) ||
    (range === 'positive' && !(rounded > 0))
  ) {
    const requirement =
      range === 'finite'
        ? 'a finite number'
        : range === 'positive'
          ? 'a finite positive number'
          : 'a finite number of 0 or more';
    throw new RangeError(`${field} needs ${requirement}, such as 0.5. It got ${String(value)}.`);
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
