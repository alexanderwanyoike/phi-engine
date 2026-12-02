import type { Color } from '../math/Color';

export interface HudBarDef {
  x: number;
  y: number;
  width: number;
  height: number;
  fill: number;
  color: Color;
  bgColor?: Color;
}
