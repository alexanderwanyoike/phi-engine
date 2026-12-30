import type { LayerName } from './LayerName';

/**
 * New values for a piece of cloth. A value that is not given keeps its current value. The values
 * stay until `reset()`, also while the piece is off.
 */
export interface ClothPatch {
  /** Above 0 up to 1. */
  stretchStiffness?: number;
  /** Above 0 up to 1. */
  bendStiffness?: number;
  /** 0 or more. */
  damping?: number;
  /** Above 0, in kilograms, for the whole piece. */
  mass?: number;
  /** The layers that the piece collides with. */
  mask?: readonly LayerName[];
}
