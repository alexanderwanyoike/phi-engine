/**
 * The numbers of a number, vector or colour param, in the order of its wire array. The keys
 * choose the form, so a colour needs r, g, b and a, and an object with z needs x, y and z.
 * Gives `undefined` when the value has no such form or a value of the form is not a number.
 */
export function paramNumbers(value: unknown): number[] | undefined {
  if (typeof value === 'number') return [value];
  if (typeof value !== 'object' || value === null) return undefined;
  const record = value as Record<string, unknown>;
  let keys = ['x', 'y'];
  if ('r' in record) keys = ['r', 'g', 'b', 'a'];
  else if ('z' in record) keys = ['x', 'y', 'z'];
  const numbers = keys.map((key) => record[key]);
  return numbers.every((number) => typeof number === 'number') ? numbers : undefined;
}
