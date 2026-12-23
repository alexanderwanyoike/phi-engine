import type { WindowMode } from './WindowMode';

/** What `Display.apply()` can change here. A menu shows only these options. */
export interface DisplaySupport {
  readonly windowModes: readonly WindowMode[];
  /** `Display.modes` has the video modes for exclusive fullscreen. */
  readonly modes: boolean;
  /** The game can set the size of its window. */
  readonly sizes: boolean;
  /** The game can move its window to an item of `Display.monitors`. */
  readonly monitors: boolean;
  readonly vsync: boolean;
  readonly frameLimit: boolean;
}
