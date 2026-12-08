export interface TimeService {
  elapsed: number;
  delta: number;
  fixedDelta: number;
  frame: number;

  /** The fraction of the next fixed step, from 0 to 1. */
  readonly fixedFraction: number;
}
