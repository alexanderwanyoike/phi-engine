import { Color } from 'phi-engine/math';
// @ts-expect-error The name is `Body3D`.
import { Body } from 'phi-engine/physics';

export { Body };

export const oldColours = [
  // @ts-expect-error A game defines its own colours.
  Color.NEON_CYAN,
  // @ts-expect-error A game defines its own colours.
  Color.NEON_MAGENTA,
  // @ts-expect-error A game defines its own colours.
  Color.NEON_ORANGE,
  // @ts-expect-error A game defines its own colours.
  Color.NEON_LIME,
  // @ts-expect-error A game defines its own colours.
  Color.NEON_GOLD,
  // @ts-expect-error A game defines its own colours.
  Color.DANGER_RED,
  // @ts-expect-error A game defines its own colours.
  Color.SLATE_METAL,
];
