import type { DisplayChange } from '../settings/DisplayChange';
import type { DisplayMode } from '../settings/DisplayMode';
import type { DisplayMonitor } from '../settings/DisplayMonitor';
import type { DisplayState } from '../settings/DisplayState';
import type { DisplaySupport } from '../settings/DisplaySupport';

/** What a display call can change. Rust gives it with the names of the script API. */
export interface DisplayStateWire {
  readonly current: DisplayState;
  readonly change: DisplayChange;
}

export interface DisplayWire extends DisplayStateWire {
  readonly supports: DisplaySupport;
  readonly monitors: readonly DisplayMonitor[];
  readonly windowMonitor: string | null;
  readonly modes: readonly DisplayMode[];
}
