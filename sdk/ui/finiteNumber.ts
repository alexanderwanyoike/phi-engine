/**
 * Gives the value if it is finite. Rust cannot read NaN or Infinity, so an error here points
 * to the script line that set the value.
 */
export function finiteNumber(property: string, value: number): number {
  if (!Number.isFinite(value)) {
    throw new Error(`${property} must be a finite number, not ${value}.`);
  }
  return value;
}
