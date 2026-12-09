export interface TimeService {
  readonly elapsed: number;
  readonly delta: number;
  readonly fixedDelta: number;
  readonly frame: number;

  /** The fraction of the next fixed step, from 0 to 1. */
  readonly fixedFraction: number;
}
