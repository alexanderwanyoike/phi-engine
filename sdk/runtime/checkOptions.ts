import { describeOption } from './describeOption';
import { unknownOption } from './unknownOption';

export function checkOptions(
  name: string,
  options: unknown,
  fields: readonly string[],
  example: string,
): void {
  if (options === undefined) return;
  if (options === null || typeof options !== 'object' || Array.isArray(options)) {
    throw new TypeError(
      `${name} needs options, such as ${example}. It got ${describeOption(options)}.`,
    );
  }
  const key = Object.keys(options).find((field) => !fields.includes(field));
  if (key === undefined) return;
  throw unknownOption(name, key, fields, example);
}
