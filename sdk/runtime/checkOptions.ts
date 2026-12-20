import { describeOption } from './describeOption';
import { unknownOption } from './unknownOption';

/** Checks the options of a call that has no default options. */
export function checkRequiredOptions(
  name: string,
  options: unknown,
  fields: readonly string[],
  example: string,
): void {
  if (options === null || typeof options !== 'object' || Array.isArray(options)) {
    throw new TypeError(
      `${name} needs options, such as ${example}. It got ${describeOption(options)}.`,
    );
  }
  const key = Object.keys(options).find((field) => !fields.includes(field));
  if (key === undefined) return;
  throw unknownOption(name, key, fields, example);
}

export function checkOptions(
  name: string,
  options: unknown,
  fields: readonly string[],
  example: string,
): void {
  if (options === undefined) return;
  checkRequiredOptions(name, options, fields, example);
}
