import { Color } from '../math/Color';
import type { CameraClear } from '../render/CameraClear';

/** The `clear` field of a camera on the wire. */
export type ClearWire = 'sky' | { color: Pick<Color, 'r' | 'g' | 'b' | 'a'> };

export function clearToWire(clear: CameraClear): ClearWire {
  return clear === 'sky' ? clear : { color: clear };
}

/** The camera clear of the wire, with a frozen colour. */
export function clearFromWire(clear: ClearWire): CameraClear {
  if (clear === 'sky') return clear;
  const { r, g, b, a } = clear.color;
  return Object.freeze(new Color(r, g, b, a));
}
