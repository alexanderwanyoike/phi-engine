import type { InputSnapshotWire } from './InputSnapshotWire';
import type { EngineOutputBus } from './EngineOutputBus';
import { Cursor } from '../input/Cursor';
import type { CursorMode } from '../input/CursorMode';
import type { CursorState } from '../input/CursorState';
import type { InputService } from '../input/InputService';
import { runtimeTime } from './RuntimeTime';
import { Vector2 } from '../math/Vector2';
import type { ButtonFacts } from './ButtonFacts';
import type { ButtonRecordWire } from './ButtonRecordWire';
import { answer } from './internal';
import type { ActionName } from '../input/ActionName';
import type { AxisName } from '../input/AxisName';
import type { InputDevice } from '../input/InputDevice';
import type { KeyName } from '../input/KeyName';
import type { PressQuestion } from '../input/PressQuestion';

const sharedFacts: {
  down: boolean;
  pressed: boolean;
  released: boolean;
  pressedStep: number | null;
  releasedStep: number | null;
  step: number;
  fixedDelta: number;
} = {
  down: false,
  pressed: false,
  released: false,
  pressedStep: null,
  releasedStep: null,
  step: 0,
  fixedDelta: 0,
};

/** Rust sends no record for a button that was never pressed, so it is up. */
function facts(record: ButtonRecordWire | undefined, step: number): ButtonFacts {
  if (record !== undefined) {
    sharedFacts.down = record.down;
    sharedFacts.pressed = record.pressed;
    sharedFacts.released = record.released;
    sharedFacts.pressedStep = record.pressed_step;
    sharedFacts.releasedStep = record.released_step;
  } else {
    sharedFacts.down = false;
    sharedFacts.pressed = false;
    sharedFacts.released = false;
    sharedFacts.pressedStep = null;
    sharedFacts.releasedStep = null;
  }
  sharedFacts.step = step;
  sharedFacts.fixedDelta = runtimeTime.fixedDelta;
  return sharedFacts;
}

export class RuntimeInput implements InputService {
  private snap: InputSnapshotWire = {
    step: 0,
    actions: {},
    keys: {},
    axes: {},
    mouse_ndc: [0, 0],
    mouse_delta: [0, 0],
    step_mouse_delta: [0, 0],
    cursor_state: Cursor.Free,
    last_device: 'keyboard',
  };

  private fixedStep = false;

  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  sync(snapshot: InputSnapshotWire, fixedStep: boolean): void {
    this.snap = snapshot;
    this.fixedStep = fixedStep;
  }

  action<A extends boolean | number>(name: ActionName, question: PressQuestion<A>): A {
    return question[answer](facts(this.snap.actions[name], this.snap.step));
  }

  axis(name: AxisName): number {
    return this.snap.axes[name] ?? 0;
  }

  vector(x: AxisName, y: AxisName): Vector2 {
    const v = new Vector2(this.axis(x), this.axis(y));
    return v.lengthSquared() > 1.0 ? v.normalized() : v;
  }

  key<A extends boolean | number>(key: KeyName, question: PressQuestion<A>): A {
    return question[answer](facts(this.snap.keys[key], this.snap.step));
  }

  get lastDevice(): InputDevice {
    return this.snap.last_device;
  }

  mouseDelta(): Vector2 {
    const [x, y] = this.fixedStep ? this.snap.step_mouse_delta : this.snap.mouse_delta;
    return new Vector2(x, y);
  }

  setCursor(mode: CursorMode, options?: { freeInMenus?: boolean }): void {
    this.bus?.setCursor(mode, options?.freeInMenus ?? true);
  }

  cursor(): CursorState {
    return this.snap.cursor_state;
  }

  mousePosition(): Vector2 {
    return new Vector2(this.snap.mouse_ndc[0] ?? 0, this.snap.mouse_ndc[1] ?? 0);
  }
}

export const runtimeInput = new RuntimeInput();
