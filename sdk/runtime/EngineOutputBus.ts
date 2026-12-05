import type { PostProcessPatch } from '../render/PostProcessService';
import type { SoundName } from '../audio/SoundName';

export interface EngineOutputBus {
  playSound(sound: SoundName): void;
  setCamera2D(x: number, y: number, halfHeight?: number): void;
  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
  ): void;
  setPostProcess(patch: PostProcessPatch): void;
  setPaused(paused: boolean): void;
  setTextScale(scale: number): void;
  quit(): void;
  changeScene(path: string): void;
  log(message: string): void;
}
