import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { describeOption } from '../runtime/describeOption';

function describe(value: unknown): string {
  if (value instanceof Vector2) return 'a Vector2';
  if (value instanceof Vector3) return 'a Vector3';
  return describeOption(value);
}

/** `example` is a correct vector, such as `new Vector2(0.5, 0)`. */
export function wrongVector(value: unknown, field: string, example: string): RangeError {
  const type = example.slice('new '.length, example.indexOf('('));
  return new RangeError(`${field} needs a ${type}, such as ${example}. It got ${describe(value)}.`);
}
