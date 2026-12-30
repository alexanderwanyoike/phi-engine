import { nearestField } from './nearestField';

function words(field: string): string[] {
  return field.split(/(?=[A-Z])/);
}

/**
 * The error for an option that `name` does not know. A key can be near a field, or near the
 * first or the last word of a field, so 'spred' finds 'spreadDegrees' and 'stiffnes' finds
 * 'stretchStiffness'. On a tie, the first field wins.
 */
export function unknownOption(
  name: string,
  key: string,
  fields: readonly string[],
  example: string,
): TypeError {
  const fieldOf = new Map<string, string>();
  for (const field of fields) {
    const all = words(field);
    for (const word of [field, all[0], all[all.length - 1].toLowerCase()]) {
      if (!fieldOf.has(word)) fieldOf.set(word, field);
    }
  }
  const nearest = nearestField(key, [...fieldOf.keys()]);
  const hint = nearest
    ? `Did you mean '${fieldOf.get(nearest)}'?`
    : `Use an option such as ${example}.`;
  return new TypeError(`${name} does not know the option '${key}'. ${hint}`);
}
