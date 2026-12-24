import type { ViewLayerSelection } from '../render/ViewLayerSelection';
import type { PlayAnimationWire, SetAnimationLayerWire, StopAnimationWire } from './AnimationWire';
import type {
  BurstParticlesWire,
  ClearParticlesWire,
  SetParticleEmitterWire,
  SetParticlesWire,
} from './ParticlesWire';
import type { EnvironmentPatch } from '../render/EnvironmentPatch';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import type { ShapeHit } from '../physics/ShapeHit';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import type { PlaySoundWire, SetBusWire } from './AudioWire';
import type { DisplayCommandWire } from './DisplayCommandWire';
import type { MarkSaveDamagedWire, WriteSaveWire } from './SavesWire';
import type { PostProcessPatch } from '../render/PostProcessPatch';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
import type { CursorMode } from '../input/CursorMode';
import type { VibrateWire } from './VibrateWire';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import type { CharacterMovement } from './moveCharacter';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';

export interface EngineOutputBus {
  playAnimation(args: PlayAnimationWire): void;
  setAnimationLayer(args: SetAnimationLayerWire): void;
  stopAnimation(args: StopAnimationWire): void;
  setParticles(args: SetParticlesWire): void;
  clearParticles(args: ClearParticlesWire): void;
  setParticleEmitter(args: SetParticleEmitterWire): void;
  burstParticles(args: BurstParticlesWire): void;
  playSound(sound: PlaySoundWire): number;
  stopSound(id: number, fadeSeconds: number): void;
  setSoundVolume(id: number, volume: number, seconds: number): void;
  setAudioVolume(volume: number): void;
  setBus(change: SetBusWire): void;
  stopBus(bus: string, fadeSeconds: number): void;
  preloadAssets(paths: readonly string[]): void;
  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): RayHit | null;
  interpolatedPosition(id: number): Vector3 | null;
  interpolatedPosition2d(id: number): Vector2 | null;
  resetPhysicsInterpolation(id: number): void;
  resetPhysicsInterpolation2d(id: number): void;
  moveCharacter(
    entity: Entity,
    velocity: Vector3,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement;
  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): ShapeHit | null;
  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions): Entity[];
  applyImpulse(id: number, impulse: [number, number, number]): void;
  applyImpulse2d(id: number, impulse: [number, number]): void;
  setCamera2D(x: number, y: number, halfHeight?: number, layers?: ViewLayerSelection): void;
  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
    layers?: ViewLayerSelection,
  ): void;
  setPostProcess(patch: PostProcessPatch): void;
  setEnvironment(patch: EnvironmentPatch): void;
  setPaused(paused: boolean): void;
  setCursor(mode: CursorMode, freeInMenus: boolean): void;
  vibrate(pulse: VibrateWire): void;
  stopVibration(): void;
  setVibration(strength: number): void;
  setTextScale(scale: number): void;
  saveSettings(): void;
  resetSettings(): void;
  changeDisplay(command: DisplayCommandWire): void;
  writeSave(save: WriteSaveWire): void;
  deleteSave(file: string, slot: string): void;
  markSaveDamaged(mark: MarkSaveDamagedWire): void;
  quit(): void;
  changeScene(path: string): void;
  setShadowMarkers(id: number, patch: ShadowMarkerPatch): void;
  log(message: string): void;
}
