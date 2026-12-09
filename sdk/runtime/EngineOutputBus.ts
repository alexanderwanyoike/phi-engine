import type { SkyLightPatch } from '../render/SkyLightPatch';
import type { SoundName } from '../audio/SoundName';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';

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
  setEnvironment(patch: SkyLightPatch): void;
  setPaused(paused: boolean): void;
  setTextScale(scale: number): void;
  quit(): void;
  changeScene(path: string): void;
  setShadowMarkers(id: number, patch: ShadowMarkerPatch): void;
  log(message: string): void;
}
