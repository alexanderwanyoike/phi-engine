import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { PauseReason } from './PauseReason';

export class GameService {
  private bus: EngineOutputBus | null = null;

  private reason: PauseReason | null = null;

  private quitAllowed = false;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /** @internal */
  sync(pauseReason: PauseReason | null, canQuit: boolean): void {
    this.reason = pauseReason;
    this.quitAllowed = canQuit;
  }

  /**
   * True where `quit()` closes the game, as in a desktop window. A page cannot close its tab,
   * so on the web it is false. Show a Quit button only when it is true.
   */
  get canQuit(): boolean {
    return this.quitAllowed;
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

  /** Pauses the game. `paused` changes on the next step. */
  pause(): void {
    this.bus?.setPaused(true);
  }

  /** Resumes the game. `paused` changes on the next step. */
  resume(): void {
    this.bus?.setPaused(false);
  }

  /** Closes the game after this step. Where `canQuit` is false, it does nothing. */
  quit(): void {
    this.bus?.quit();
  }
}
