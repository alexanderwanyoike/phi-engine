/** Gives the value if it is a finite number of 0 or more. Rust makes the same check. */
export function checkEmissive(property: string, value: number): number {
  if (Number.isFinite(value) && value >= 0) return value;
  throw new RangeError(
    `${property} needs a finite number of 0 or more, such as 4. It got ${value}.`,
  );
}
