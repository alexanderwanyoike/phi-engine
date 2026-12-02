export class TimeService {
  public elapsed = 0;

  public delta = 1 / 60;

  public fixedDelta = 1 / 60;

  public frame = 0;

  /** @internal */
  _sync(elapsed: number, delta: number, fixedDelta: number, frame: number): void {
    this.elapsed = elapsed;
    this.delta = delta;
    this.fixedDelta = fixedDelta;
    this.frame = frame;
  }
}
