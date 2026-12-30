import { nearestField } from './nearestField';

function words(field: string): string[] {
  return field.split(/(?=[A-Z])/);
}

/**
 * The error for an option that `name` does not know. A key can be near a field, or near the
 * first or the last word of a field, so 'spred' finds 'spreadDegrees' and 'stiffnes' finds
 * 'stretchStiffness'. On a tie, the first field wins, and a last word comes after the others.
 */
export function unknownOption(
  name: string,
  key: string,
  fields: readonly string[],
  example: string,
): TypeError {
  // The last words go after all full names and first words, so a last word cannot hide a field
  // or change the hint of a first word.
  const pairs: (readonly [string, string])[] = [
    ...fields.flatMap((field) => [[field, field] as const, [words(field)[0], field] as const]),
    ...fields.map((field) => [words(field).at(-1)?.toLowerCase() ?? field, field] as const),
  ];
  const fieldOf = new Map<string, string>();
  for (const [word, field] of pairs) {
    if (!fieldOf.has(word)) fieldOf.set(word, field);
  }
  const nearest = nearestField(key, [...fieldOf.keys()]);
  const hint = nearest
    ? `Did you mean '${fieldOf.get(nearest)}'?`
    : `Use an option such as ${example}.`;
  return new TypeError(`${name} does not know the option '${key}'. ${hint}`);
}
