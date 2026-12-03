import { Vector2 } from '../math/Vector2';
import type { InputDevice } from './InputDevice';

export interface InputSnapshotWire {
  actions_pressed: Record<string, boolean>;
  actions_just_pressed: Record<string, boolean>;
  actions_just_released: Record<string, boolean>;
  axes: Record<string, number>;
  keys_down: string[];
  mouse_ndc: [number, number];
  last_device: InputDevice;
}

/**
 * Data-driven Input service (Godot `Input` / Unity `InputSystem` style).
 * Queries actions and axes configured in the game's `phi.toml`.
 */
export class InputService {
  private snap: InputSnapshotWire = {
    actions_pressed: {},
    actions_just_pressed: {},
    actions_just_released: {},
    axes: {},
    keys_down: [],
    mouse_ndc: [0, 0],
    last_device: 'keyboard',
  };

  /** @internal */
  sync(snapshot: InputSnapshotWire): void {
    this.snap = snapshot;
  }

  action(name: string): boolean {
    return Boolean(this.snap.actions_pressed[name]);
  }

  actionJustPressed(name: string): boolean {
    return Boolean(this.snap.actions_just_pressed[name]);
  }

  actionJustReleased(name: string): boolean {
    return Boolean(this.snap.actions_just_released[name]);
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
    return this.snap.keys_down.some((k) => k.toLowerCase() === target);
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
}
