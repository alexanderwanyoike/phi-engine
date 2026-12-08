import type { TimeService } from './TimeService';
import { timeSync } from '../runtime/internal';

export class RuntimeTime implements TimeService {
  #elapsed = 0;

  #delta = 1 / 60;

  #fixedDelta = 1 / 60;

  #frame = 0;

  #fixedFraction = 0;

  get elapsed(): number {
    return this.#elapsed;
  }

  get delta(): number {
    return this.#delta;
  }

  get fixedDelta(): number {
    return this.#fixedDelta;
  }

  get frame(): number {
    return this.#frame;
  }

  get fixedFraction(): number {
    return this.#fixedFraction;
  }

  [timeSync](
    elapsed: number,
    delta: number,
    fixedDelta: number,
    frame: number,
    fixedFraction: number,
  ): void {
    this.#elapsed = elapsed;
    this.#delta = delta;
    this.#fixedDelta = fixedDelta;
    this.#frame = frame;
    this.#fixedFraction = fixedFraction;
  }
}
