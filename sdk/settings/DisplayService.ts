import type { DisplayChange } from './DisplayChange';
import type { DisplayMode } from './DisplayMode';
import type { DisplayMonitor } from './DisplayMonitor';
import type { DisplayPatch } from './DisplayPatch';
import type { DisplayState } from './DisplayState';
import type { DisplaySupport } from './DisplaySupport';

/** The display of the player. `Settings.save()` saves the values that the player kept. */
export interface DisplayService {
  readonly supports: DisplaySupport;
  readonly monitors: readonly DisplayMonitor[];
  /**
   * The `id` of the item of `monitors` that has the window, also when the player selected no
   * monitor. `null` when the display gives no list of monitors, as in a browser, or when the
   * system gives no monitor of the list for the window.
   */
  readonly windowMonitor: string | null;
  /** The video modes of the monitor of the window, largest first. */
  readonly modes: readonly DisplayMode[];
  /** The values that the display uses now, also while a change waits. */
  readonly current: DisplayState;
  /** The state of the last change of the window, such as `waiting`. */
  readonly change: DisplayChange;
  /**
   * Changes the values of the patch. A new window mode, mode, size or monitor waits for
   * `confirm()` and goes back after `confirmSeconds`, from 5 to 60 seconds. The default is 15.
   * Vsync and the frame limit change with no wait.
   *
   * A value that the display cannot use gives an error and changes nothing.
   */
  apply(patch: DisplayPatch, options?: { readonly confirmSeconds?: number }): void;
  /** Keeps the change that waits. To save it, call `Settings.save()` after it. */
  confirm(): void;
  /** Puts the old values back, if a change waits. */
  revert(): void;
}
