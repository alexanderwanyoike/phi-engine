import type { Color } from './Color';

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
