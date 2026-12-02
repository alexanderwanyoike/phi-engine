import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { PauseReason } from './PauseReason';

export class GameService {
  private bus: EngineOutputBus | null = null;

  private reason: PauseReason | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /** @internal */
  sync(pauseReason: PauseReason | null): void {
    this.reason = pauseReason;
  }

  /**
   * True while the game is paused. A paused game runs no fixed updates, its time does not
   * increase, and only components with `runsWhenPaused` get `onUpdate()`.
   */
  get paused(): boolean {
    return this.reason !== null;
  }

  /** Why the game is paused, or null while it runs. */
  get pauseReason(): PauseReason | null {
    return this.reason;
  }

  /** Pauses the game. Rust applies it after this step, so `paused` changes on the next step. */
  pause(): void {
    this.bus?.setPaused(true);
  }

  /** Resumes the game. Rust applies it after this step, so `paused` changes on the next step. */
  resume(): void {
    this.bus?.setPaused(false);
  }
}
