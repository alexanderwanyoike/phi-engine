import type { Color } from '../math/Color';
import type { Align } from './Align';

/** The options of a row or a column. Lengths are in UI units. */
export interface ContainerOptions {
  /** The space between the children. The default is `Theme.gap`. */
  gap?: number;
  /** The space inside the edges. The default is 0. */
  padding?: number;
  /** The position of the children across the direction. The default is `start`. */
  align?: Align;
  /** Moves children to a new line when they do not fit. The default is false. */
  wrap?: boolean;
  /** The default is none. */
  background?: Color | null;
  /** The default is `Theme.cornerRadius`. */
  cornerRadius?: number;
}
