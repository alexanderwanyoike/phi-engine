import { describeOption } from './describeOption';

/** Throws a `TypeError` with the name of the option when `value` is not a boolean. */
export function checkVisible(value: unknown, name: string): void {
  if (typeof value !== 'boolean') {
    throw new TypeError(`${name} needs true or false. It got ${describeOption(value)}.`);
  }
}
