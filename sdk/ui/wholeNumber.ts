const I32_MIN = -(2 ** 31);
const I32_MAX = 2 ** 31 - 1;

/** Gives the value if it is a whole number that Rust can keep in an `i32`. */
export function wholeNumber(property: string, value: number): number {
  if (!Number.isInteger(value) || value < I32_MIN || value > I32_MAX) {
    throw new Error(
      `${property} must be a whole number from ${I32_MIN} to ${I32_MAX}, not ${value}.`,
    );
  }
  return value;
}
