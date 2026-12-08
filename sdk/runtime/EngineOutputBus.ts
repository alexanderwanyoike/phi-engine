import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import type { SoundName } from '../audio/SoundName';
import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import type { CharacterMovement } from './moveCharacter';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';

export interface EngineOutputBus {
  playSound(sound: SoundName): void;
  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): RayHit | null;
  moveCharacter(
    entity: Entity,
    velocity: Vector3,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement;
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
