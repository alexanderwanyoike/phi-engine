import { Vector2 } from '../math/Vector2';
import type { ButtonFacts } from '../runtime/ButtonFacts';
import type { ButtonRecordWire } from '../runtime/ButtonRecordWire';
import type { InputDevice } from './InputDevice';

export interface InputSnapshotWire {
  /** The number of this fixed step, or of the last fixed step in the frame phase. */
  step: number;
  /** A record for each action that was pressed at least once, in the view of the phase. */
  actions: Record<string, ButtonRecordWire>;
  /** A record for each key that was pressed at least once, in the view of the phase. */
  keys: Record<string, ButtonRecordWire>;
  axes: Record<string, number>;
  mouse_ndc: [number, number];
  last_device: InputDevice;
}

/**
 * Data-driven Input service (Godot `Input` / Unity `InputSystem` style).
 * Queries actions and axes configured in the game's `phi.toml`.
 */
export class InputService {
  private snap: InputSnapshotWire = {
    step: 0,
    actions: {},
    keys: {},
    axes: {},
    mouse_ndc: [0, 0],
    last_device: 'keyboard',
  };

  private fixedDelta = 1 / 60;

  /** @internal */
  sync(snapshot: InputSnapshotWire, fixedDelta: number): void {
    this.snap = snapshot;
    this.fixedDelta = fixedDelta;
  }

  action(name: string): boolean {
    return this.facts(this.snap.actions[name]).down;
  }

  actionJustPressed(name: string): boolean {
    return this.facts(this.snap.actions[name]).pressed;
  }

  actionJustReleased(name: string): boolean {
    return this.facts(this.snap.actions[name]).released;
  }

  axis(name: string): number {
    return this.snap.axes[name] ?? 0;
  }

  vector(axisX: string, axisY: string): Vector2 {
    const v = new Vector2(this.axis(axisX), this.axis(axisY));
    return v.lengthSquared() > 1.0 ? v.normalized() : v;
  }

  keyDown(keyName: string): boolean {
    const target = keyName.toLowerCase();
    return Object.entries(this.snap.keys).some(
      ([key, record]) => key.toLowerCase() === target && this.facts(record).down,
    );
  }

  /**
   * The device of the last press or move of the player: `keyboard` before any input. Use it
   * to show the control help of that device.
   */
  get lastDevice(): InputDevice {
    return this.snap.last_device;
  }

  mouseNdc(): Vector2 {
    return new Vector2(this.snap.mouse_ndc[0] ?? 0, this.snap.mouse_ndc[1] ?? 0);
  }

  /** Rust sends no record for a button that was never pressed, so it is up. */
  private facts(record: ButtonRecordWire | undefined): ButtonFacts {
    return {
      down: record?.down ?? false,
      pressed: record?.pressed ?? false,
      released: record?.released ?? false,
      pressedStep: record?.pressed_step ?? null,
      releasedStep: record?.released_step ?? null,
      step: this.snap.step,
      fixedDelta: this.fixedDelta,
    };
  }
}
