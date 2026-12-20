import type { ModelPath } from '../assets/ModelPath';

/** A marker that the clock of a playing main clip passed. The object is frozen. */
export interface MarkerEvent<L extends string = never> {
  readonly name: string;
  readonly clip: string;
  readonly clipFile: ModelPath;
  /** The layer name, or null for the base. */
  readonly layer: L | null;
  /** The marker time in seconds. */
  readonly time: number;
  /** The clip weight times the layer weight, from 0 to 1. */
  readonly weight: number;
}
