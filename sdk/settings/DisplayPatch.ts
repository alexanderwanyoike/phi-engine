import type { DisplayMode } from './DisplayMode';
import type { DisplaySize } from './DisplaySize';
import type { WindowMode } from './WindowMode';

/** A change of some display values. A value that is not there does not change. */
export interface DisplayPatch {
  readonly windowMode?: WindowMode;
  /** An item of `Display.modes`. It goes to exclusive fullscreen. */
  readonly mode?: DisplayMode;
  /** It goes to a window of this size. */
  readonly size?: DisplaySize;
  /** The id of an item of `Display.monitors`. */
  readonly monitor?: string;
  readonly vsync?: boolean;
  /** The largest number of frames in each second, 20 or more. 0 is no limit. */
  readonly frameLimit?: number;
}
