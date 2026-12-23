import type { DisplayMode } from './DisplayMode';
import type { DisplaySize } from './DisplaySize';
import type { WindowMode } from './WindowMode';

/** The values that the display uses now, with the names of `DisplayPatch`. */
export interface DisplayState {
  readonly windowMode: WindowMode;
  /** The mode for fullscreen. `null` is the current mode of the monitor. */
  readonly mode: DisplayMode | null;
  /** The size for a window. `null` is the size of `[window]` in `phi.toml`. */
  readonly size: DisplaySize | null;
  /** The id of the monitor. `null` is the monitor that the system selected. */
  readonly monitor: string | null;
  readonly vsync: boolean;
  /** The largest number of frames in each second. 0 is no limit. */
  readonly frameLimit: number;
}
