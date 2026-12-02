import type { Color } from './Color';
import { Vector2 } from './Vector2';
import type { Vector3 } from './Vector3';

export type SoundName = 'shoot' | 'hit' | 'explosion' | 'pickup' | 'dash' | 'level_up' | 'jump';

export interface HudBarDef {
  x: number;
  y: number;
  width: number;
  height: number;
  fill: number;
  color: Color;
  bgColor?: Color;
}

export interface InputSnapshotWire {
  actions_pressed: Record<string, boolean>;
  actions_just_pressed: Record<string, boolean>;
  actions_just_released: Record<string, boolean>;
  axes: Record<string, number>;
  keys_down: string[];
  mouse_ndc: [number, number];
}

export interface EngineOutputBus {
  playSound(sound: SoundName): void;
  setCamera2D(x: number, y: number, halfHeight?: number): void;
  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
  ): void;
  setHud(bars: HudBarDef[], statusTitle?: string): void;
  setPostProcess(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void;
  log(message: string): void;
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
  };

  /** @internal */
  _sync(snapshot: InputSnapshotWire): void {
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

  mouseNdc(): Vector2 {
    return new Vector2(this.snap.mouse_ndc[0] ?? 0, this.snap.mouse_ndc[1] ?? 0);
  }
}

export class TimeService {
  public elapsed = 0;

  public delta = 1 / 60;

  public fixedDelta = 1 / 60;

  public frame = 0;

  /** @internal */
  _sync(elapsed: number, delta: number, fixedDelta: number, frame: number): void {
    this.elapsed = elapsed;
    this.delta = delta;
    this.fixedDelta = fixedDelta;
    this.frame = frame;
  }
}

export class AudioService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  play(sound: SoundName): void {
    this.bus?.playSound(sound);
  }
}

export class CameraService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set2D(x: number, y: number, halfHeight?: number): void {
    this.bus?.setCamera2D(x, y, halfHeight);
  }

  set3D(position: Vector3, target: Vector3, fovDegrees?: number): void {
    this.bus?.setCamera3D(position.toTuple(), target.toTuple(), fovDegrees);
  }
}

export class HudService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  setBars(bars: HudBarDef[], statusTitle?: string): void {
    this.bus?.setHud(bars, statusTitle);
  }
}

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void {
    this.bus?.setPostProcess(patch);
  }
}

export const Input = new InputService();
export const Time = new TimeService();
export const Audio = new AudioService();
export const Camera = new CameraService();
export const Hud = new HudService();
export const PostProcess = new PostProcessService();
