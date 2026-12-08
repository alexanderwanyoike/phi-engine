import type { SoundName } from '../audio/SoundName';

export interface EngineOutputBus {
  playSound(sound: SoundName): void;
  preloadAssets(paths: readonly string[]): void;
  setCamera2D(x: number, y: number, halfHeight?: number): void;
  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
  ): void;
  setPostProcess(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void;
  setPaused(paused: boolean): void;
  setTextScale(scale: number): void;
  quit(): void;
  changeScene(path: string): void;
  log(message: string): void;
}
