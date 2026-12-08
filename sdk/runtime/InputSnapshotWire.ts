import type { CursorMode } from '../input/CursorMode';
import type { CursorState } from '../input/CursorState';
import type { InputDevice } from '../input/InputDevice';
import type { ButtonRecordWire } from './ButtonRecordWire';

export interface InputSnapshotWire {
  /** The number of this fixed step, or of the last fixed step in the frame phase. */
  step: number;
  /** A record for each action that was pressed at least once, in the view of the phase. */
  actions: Record<string, ButtonRecordWire>;
  /** A record for each key that was pressed at least once, in the view of the phase. */
  keys: Record<string, ButtonRecordWire>;
  axes: Record<string, number>;
  mouse_ndc: [number, number];
  mouse_delta: [number, number];
  step_mouse_delta: [number, number];
  cursor_mode: CursorMode;
  cursor_state: CursorState;
  last_device: InputDevice;
}
