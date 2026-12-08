export function checkShadowBias(call: string, value: number, example: number): void {
  if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
    throw new RangeError(`${call} needs a finite number, such as ${example}. It got ${value}.`);
  }
}
