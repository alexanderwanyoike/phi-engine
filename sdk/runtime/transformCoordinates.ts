type Coordinates = Readonly<{ x: number; y: number; z?: number }>;

export function describeTransformValue(value: unknown): string {
  if (value === null) return 'null';
  if (Array.isArray(value)) return 'an array';
  if (typeof value === 'string') return value;
  if (
    typeof value === 'number' ||
    typeof value === 'boolean' ||
    typeof value === 'bigint' ||
    typeof value === 'symbol' ||
    value === undefined
  ) {
    return String(value);
  }
  return typeof value === 'function' ? 'a function' : 'an object';
}

export function checkTransformOptions(
  value: unknown,
  call: string,
  fields: readonly string[],
): void {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new TypeError(
      `${call} needs transform options, such as { x: 1 }. It got ${describeTransformValue(value)}.`,
    );
  }
  const unknown = Object.keys(value).find((key) => !fields.includes(key));
  if (unknown !== undefined) {
    throw new TypeError(`${call} does not accept '${unknown}'. Use a transform field, such as x.`);
  }
}

export function checkTransformNumber(
  call: string,
  field: string,
  value: number | undefined,
  required = false,
): void {
  if (value === undefined && !required) return;
  if (
    typeof value !== 'number' ||
    !Number.isFinite(value) ||
    !Number.isFinite(Math.fround(value))
  ) {
    throw new RangeError(
      `${call} needs ${field} to be a finite engine number, such as 1. It got ${describeTransformValue(value)}.`,
    );
  }
}

export function transformCoordinates(
  call: string,
  field: string,
  vector: Coordinates | undefined,
  scalars: Record<string, number | undefined>,
): (number | undefined)[] {
  const entries = Object.entries(scalars);
  if (vector === undefined) {
    for (const [key, value] of entries) checkTransformNumber(call, key, value);
    return Object.values(scalars);
  }
  const conflicting = entries.find(([, value]) => value !== undefined);
  if (conflicting) {
    throw new RangeError(
      `${call} needs either ${field} or ${conflicting[0]}, not both. Use only one form, such as ${conflicting[0]}: 1.`,
    );
  }
  if (vector === null || typeof vector !== 'object' || Array.isArray(vector)) {
    throw new RangeError(
      `${call} needs ${field} to be a vector, such as ${entries.length === 2 ? 'new Vector2(1, 2)' : 'new Vector3(1, 2, 3)'}. It got ${describeTransformValue(vector)}.`,
    );
  }
  const keys = ['x', 'y', 'z'] as const;
  return keys.slice(0, entries.length).map((key) => {
    const value = vector[key];
    checkTransformNumber(call, `${field}.${key}`, value, true);
    return value;
  });
}
