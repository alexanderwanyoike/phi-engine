import type { Color } from '../math/Color';

/** A stroke of the glyph curves under the letters. It does not change the layout. */
export interface TextOutline {
  /** The width outside the letters in UI units, above 0 and not more than 16. */
  readonly width: number;
  readonly color: Color;
}
