import { describeOption } from './describeOption';
import { nearestField } from './nearestField';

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
  const nearest = nearestField(key, fields);
  const hint = nearest ? `Did you mean '${nearest}'?` : `Use an option such as ${example}.`;
  throw new TypeError(`${name} does not know the option '${key}'. ${hint}`);
}
