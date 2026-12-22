import type { DisplayService } from '../settings/DisplayService';

/** A stub until the scripts get the display from Rust. */
export const runtimeDisplay: DisplayService = {
  supports: {
    windowModes: ['windowed'],
    modes: false,
    sizes: false,
    monitors: false,
    vsync: false,
    frameLimit: false,
  },
  monitors: [],
  modes: [],
  current: {
    windowMode: 'windowed',
    mode: null,
    size: null,
    monitor: null,
    vsync: true,
    frameLimit: 0,
  },
  change: { state: 'none' },
  apply() {},
  confirm() {},
  revert() {},
};
