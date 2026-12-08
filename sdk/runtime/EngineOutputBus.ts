import type { SoundName } from '../audio/SoundName';
import type { Vector3 } from '../math/Vector3';

export interface EngineOutputBus {
  playSound(sound: SoundName): void;
  interpolatedPosition(id: number): Vector3 | null;
  resetPhysicsInterpolation(id: number): void;
  applyImpulse(id: number, impulse: [number, number, number]): void;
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
