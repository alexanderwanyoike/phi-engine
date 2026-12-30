import { nearestField } from './nearestField';

function words(field: string): string[] {
  return field.split(/(?=[A-Z])/);
}

/**
 * The error for an option that `name` does not know. A key can be near a field, or near the
 * first or the last word of a field, so 'spred' finds 'spreadDegrees' and 'stiffnes' finds
 * 'stretchStiffness'. On a tie, a full name wins, and then the first field.
 */
export function unknownOption(
  name: string,
  key: string,
  fields: readonly string[],
  example: string,
): TypeError {
  // The full names go first, so the last word of one field cannot hide another field.
  const fieldOf = new Map<string, string>(fields.map((field) => [field, field]));
  const first = fields.map((field) => [words(field)[0], field] as const);
  const last = fields.map((field) => [words(field).at(-1)?.toLowerCase() ?? field, field] as const);
  for (const [word, field] of [...first, ...last]) {
    if (!fieldOf.has(word)) fieldOf.set(word, field);
  }
  const nearest = nearestField(key, [...fieldOf.keys()]);
  const hint = nearest
    ? `Did you mean '${fieldOf.get(nearest)}'?`
    : `Use an option such as ${example}.`;
  return new TypeError(`${name} does not know the option '${key}'. ${hint}`);
}
