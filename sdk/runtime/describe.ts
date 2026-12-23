/** Quotes a string, so that '0.5' does not look like the number 0.5. */
export function describe(value: unknown): string {
  return typeof value === 'string' ? JSON.stringify(value) : String(value);
}
