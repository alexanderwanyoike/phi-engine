import type { HudBarDef } from '../render/HudBarDef';
import type { SoundName } from '../audio/SoundName';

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
  setPaused(paused: boolean): void;
  quit(): void;
  log(message: string): void;
}
