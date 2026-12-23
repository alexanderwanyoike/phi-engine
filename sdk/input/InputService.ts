import type { Vector2 } from '../math/Vector2';
import type { ActionName } from './ActionName';
import type { AxisName } from './AxisName';
import type { CursorMode } from './CursorMode';
import type { CursorState } from './CursorState';
import type { InputDevice } from './InputDevice';
import type { KeyName } from './KeyName';
import type { PressQuestion } from './PressQuestion';
import type { Pulse } from './Pulse';
import type { VibrationStatus } from './VibrationStatus';

export interface InputService {
  /** Asks a question about an action of phi.toml. The question gives the type of the answer. */
  action<A extends boolean | number>(name: ActionName, question: PressQuestion<A>): A;
  /** Asks a question about a keyboard key. Use actions for game rules. */
  key<A extends boolean | number>(key: KeyName, question: PressQuestion<A>): A;
  axis(name: AxisName): number;
  vector(x: AxisName, y: AxisName): Vector2;
  /**
   * Mouse movement in pixels, with +y down. In onUpdate, it gives this frame.
   * In onFixedUpdate, it gives movement since the last fixed step.
   */
  mouseDelta(): Vector2;
  /** The mouse position from -1 to 1 on each axis. The centre is 0, and +y is up. */
  mousePosition(): Vector2;
  /** Requests a cursor mode. The state changes on the next script step. */
  setCursor(mode: CursorMode, options?: { freeInMenus?: boolean }): void;
  /** The cursor state that the player has now. */
  cursor(): CursorState;
  /**
   * The device of the last press or move of the player: `keyboard` before any input. Use it
   * to show the control help of that device.
   */
  readonly lastDevice: InputDevice;
  /**
   * Plays a pulse on the gamepad that the player used last. It adds to the pulses that play now.
   * It does nothing where vibration is not possible.
   */
  vibrate(pulse: Pulse): void;
  /** Stops all pulses. */
  stopVibration(): void;
  /**
   * Tells if the gamepad and the strength of the player permit a pulse. It has the value from the
   * start of the script step. A game pause ends the pulses from before the pause, and with no
   * focus or during a held load no pulse plays, also when this is `ready`. It differs between
   * computers, so use it for menus and not for game rules.
   */
  readonly vibration: VibrationStatus;
}
