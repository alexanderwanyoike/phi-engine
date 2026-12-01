/// Official TypeScript SDK declarations for Phi Engine gameplay scripts.
/// Reference this file with `/// <reference path="..." />` or via `tsconfig.json`.

export type Shape2D = "quad" | "circle" | "ring" | "diamond" | "triangle";

export type SoundName =
  | "shoot"
  | "hit"
  | "explosion"
  | "pickup"
  | "dash"
  | "level_up";

export type RgbaColor = [number, number, number, number];

export interface Spawn2DOptions {
  name?: string;
  tag?: string;
  x: number;
  y: number;
  z?: number;
  rotation?: number;
  scale?: number;
  scaleX?: number;
  scaleY?: number;
  color: RgbaColor;
  emissive?: number;
  shape: Shape2D;
}

export interface HudBarDef {
  /** Left edge in NDC (-1.0 = left edge of screen, +1.0 = right edge). */
  x: number;
  /** Bottom edge in NDC (-1.0 = bottom of screen, +1.0 = top). */
  y: number;
  width: number;
  height: number;
  /** Normalized fill ratio in [0.0, 1.0]. */
  fill: number;
  color: RgbaColor;
  bgColor?: RgbaColor;
}

export interface PostProcessUpdate {
  bloomIntensity?: number;
  saturation?: number;
  exposure?: number;
}

export interface ActionInput {
  move_x: number;
  move_y: number;
  fire: boolean;
  dash: boolean;
  aim_x: number;
  aim_y: number;
}

export interface PhiContext {
  readonly dt: number;
  readonly time: number;
  readonly frame: number;
  readonly input: ActionInput;

  spawn(def: Spawn2DOptions): number;
  despawn(handle: number): void;
  setTransform(
    handle: number,
    x: number,
    y: number,
    rotation?: number,
    scaleX?: number,
    scaleY?: number,
    z?: number
  ): void;
  setColor(
    handle: number,
    r: number,
    g: number,
    b: number,
    a?: number,
    emissive?: number
  ): void;
  setCamera(x: number, y: number, halfHeight?: number): void;
  setPostProcess(patch: PostProcessUpdate): void;
  setHud(bars: HudBarDef[], statusTitle?: string): void;
  playSound(sound: SoundName): void;
  log(message: string): void;
}
