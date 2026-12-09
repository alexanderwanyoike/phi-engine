import type { PauseReason } from './PauseReason';

export interface GameService {
  /**
   * True where `quit()` closes the game, as in a desktop window. A page cannot close its tab,
   * so on the web it is false. Show a Quit button only when it is true.
   */
  readonly canQuit: boolean;
  /**
   * True while the game is paused. A paused game runs no fixed updates, its time does not
   * increase, and only components with `runsWhenPaused` get `onUpdate()`.
   */
  readonly paused: boolean;
  /** Why the game is paused, or null while it runs. */
  readonly pauseReason: PauseReason | null;
  /** Pauses the game. `paused` changes on the next step. */
  pause(): void;
  /** Resumes the game. `paused` changes on the next step. */
  resume(): void;
  /** Closes the game after this step. Where `canQuit` is false, it does nothing. */
  quit(): void;
}
