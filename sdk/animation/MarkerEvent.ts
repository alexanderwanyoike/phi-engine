import type { ModelPath } from '../assets/ModelPath';
import type { MarkerClip, MarkerName } from './MarkerName';

/** A marker that the clock of a playing main clip passed. The object is frozen. */
export interface MarkerEvent<
  M extends ModelPath,
  N extends MarkerName<M>,
  L extends string = never,
> {
  readonly name: N;
  readonly clip: MarkerClip<M, N>;
  readonly clipFile: ModelPath;
  /** The layer name, or null for the base. */
  readonly layer: L | null;
  /** The marker time in seconds. */
  readonly time: number;
  /** The clip weight times the layer weight, from 0 to 1. */
  readonly weight: number;
}
