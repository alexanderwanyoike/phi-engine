export class TimeService {
  public elapsed = 0;

  public delta = 1 / 60;

  public fixedDelta = 1 / 60;

  public frame = 0;

  #fixedFraction = 0;

  /** The fraction of the next fixed step, from 0 to 1. */
  get fixedFraction(): number {
    return this.#fixedFraction;
  }

  /** @internal */
  sync(
    elapsed: number,
    delta: number,
    fixedDelta: number,
    frame: number,
    fixedFraction: number,
  ): void {
    this.elapsed = elapsed;
    this.delta = delta;
    this.fixedDelta = fixedDelta;
    this.frame = frame;
    this.#fixedFraction = fixedFraction;
  }
}
