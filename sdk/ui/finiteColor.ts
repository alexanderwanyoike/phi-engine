import type { Color } from '../math/Color';

/** Gives a copy of the colour if each channel fits in a finite engine number. */
export function finiteColor(property: string, color: Color): Color {
  for (const channel of ['r', 'g', 'b', 'a'] as const) {
    const value = color[channel];
    if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
      throw new RangeError(
        `${property}.${channel} must be a finite number, not ${value}. Use a number such as 1.`,
      );
    }
  }
  return color.clone();
}
