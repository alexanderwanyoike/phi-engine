import type { TimeService } from '../game/TimeService';

export class RuntimeTime implements TimeService {
  private elapsedValue = 0;

  private deltaValue = 1 / 60;

  private fixedDeltaValue = 1 / 60;

  private frameValue = 0;

  private fixedFractionValue = 0;

  get elapsed(): number {
    return this.elapsedValue;
  }

  get delta(): number {
    return this.deltaValue;
  }

  get fixedDelta(): number {
    return this.fixedDeltaValue;
  }

  get frame(): number {
    return this.frameValue;
  }

  get fixedFraction(): number {
    return this.fixedFractionValue;
  }

  sync(
    elapsed: number,
    delta: number,
    fixedDelta: number,
    frame: number,
    fixedFraction: number,
  ): void {
    this.elapsedValue = elapsed;
    this.deltaValue = delta;
    this.fixedDeltaValue = fixedDelta;
    this.frameValue = frame;
    this.fixedFractionValue = fixedFraction;
  }
}

export const runtimeTime = new RuntimeTime();
