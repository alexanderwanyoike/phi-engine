/** The index of the option that is nearest to the value. */
export function nearestIndex(options: readonly number[], value: number): number {
  const distances = options.map((option) => Math.abs(option - value));
  return distances.indexOf(Math.min(...distances));
}
