import { nearestField } from './nearestField';

function firstWord(field: string): string {
  return field.split(/(?=[A-Z])/)[0];
}

/**
 * The error for an option that `name` does not know. A key can be near a field or near the
 * first word of a field, so 'spred' finds 'spreadDegrees'. On a tie, the first field wins.
 */
export function unknownOption(
  name: string,
  key: string,
  fields: readonly string[],
  example: string,
): TypeError {
  const fieldOf = new Map<string, string>();
  for (const field of fields) {
    if (!fieldOf.has(field)) fieldOf.set(field, field);
    const word = firstWord(field);
    if (!fieldOf.has(word)) fieldOf.set(word, field);
  }
  const nearest = nearestField(key, [...fieldOf.keys()]);
  const hint = nearest
    ? `Did you mean '${fieldOf.get(nearest)}'?`
    : `Use an option such as ${example}.`;
  return new TypeError(`${name} does not know the option '${key}'. ${hint}`);
}
