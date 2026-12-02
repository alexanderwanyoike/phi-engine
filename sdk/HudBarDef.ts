import type { Color } from './Color';

export interface HudBarDef {
  x: number;
  y: number;
  width: number;
  height: number;
  fill: number;
  color: Color;
  bgColor?: Color;
}
