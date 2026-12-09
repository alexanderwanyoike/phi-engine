export function describeOption(value: unknown): string {
  if (typeof value === 'string') return JSON.stringify(value);
  if (typeof value === 'bigint') return `${value}n`;
  if (Array.isArray(value)) return `an array of ${value.length} values`;
  if (value !== null && typeof value === 'object') return 'an object';
  return String(value);
}
