import { finiteNumber } from './finiteNumber';
import type { Color } from '../math/Color';

/** Gives a copy of the colour if each channel is finite. */
export function finiteColor(property: string, color: Color): Color {
  finiteNumber(`${property}.r`, color.r);
  finiteNumber(`${property}.g`, color.g);
  finiteNumber(`${property}.b`, color.b);
  finiteNumber(`${property}.a`, color.a);
  return color.clone();
}
