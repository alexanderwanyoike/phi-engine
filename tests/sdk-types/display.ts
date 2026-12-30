import {
  Display,
  type DisplayChange,
  type DisplayMonitor,
  type DisplayService,
} from 'phi-engine/settings';
import { DisplayMenu } from '../../crates/phi_engine/tests/fixtures/script_display/scripts/DisplayMenu';
import { WindowScale } from '../../crates/phi_engine/tests/fixtures/script_display/scripts/WindowScale';

export const examples = [DisplayMenu, WindowScale];
export const display: DisplayService = Display;

Display.apply({ windowMode: 'borderless', vsync: false, frameLimit: 120 });
Display.apply({ mode: Display.modes[0] }, { confirmSeconds: 20 });
Display.confirm();
Display.revert();

// @ts-expect-error No window mode has this name.
Display.apply({ windowMode: 'maximized' });
// @ts-expect-error A mode is an item of Display.modes.
Display.apply({ mode: '1920x1080' });
// @ts-expect-error A patch has no such value.
Display.apply({ refreshRate: 60 });
// @ts-expect-error The time goes in the options.
Display.apply({ windowMode: 'windowed' }, 20);
// @ts-expect-error The values are read-only.
Display.current.vsync = false;
// @ts-expect-error The lists are read-only.
Display.modes[0] = { width: 1, height: 1, refreshRate: 1 };

export const monitorLabel = ({ width, height }: DisplayMonitor, index: number): string =>
  `Monitor ${index + 1} (${width} x ${height})`;

export const secondsOf = (change: DisplayChange): number =>
  change.state === 'waiting' ? change.secondsLeft : 0;

type NotWaiting = Exclude<DisplayChange, { state: 'waiting' }>;
// @ts-expect-error Only a change that waits has a time.
export type NotWaitingSeconds = NotWaiting['secondsLeft'];

export const windowMonitorIndex = Display.monitors.findIndex(
  ({ id }) => id === Display.windowMonitor,
);
// @ts-expect-error The monitor of the window is read-only.
Display.windowMonitor = null;
