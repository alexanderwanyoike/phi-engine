import { wireSky } from './SkyWire';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';
import type { PlayAnimationWire, SetAnimationLayerWire, StopAnimationWire } from './AnimationWire';
import type {
  BurstParticlesWire,
  ClearParticlesWire,
  SetParticleEmitterWire,
  SetParticlesWire,
} from './ParticlesWire';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import { validateRayOptions } from './validateRayOptions';
import type { Entity } from '../scene/Entity';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
import { RuntimeEntity } from './RuntimeEntity';
import type { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';
import { castShape, intersectRay, intersectShape } from './physicsQueries';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import type { ShapeHit } from '../physics/ShapeHit';
import { InterpolationHistory } from './InterpolationHistory';
import { interpolationSpace2d } from './interpolationSpace2d';
import { interpolationSpace3d } from './interpolationSpace3d';
import type { EngineOutputBus } from './EngineOutputBus';
import type { PostProcessPatch } from '../render/PostProcessPatch';
import { engineData } from './internal';
import type { PlaySoundWire, SetBusWire } from './AudioWire';
import type { DisplayCommandWire } from './DisplayCommandWire';
import type { MarkSaveDamagedWire, WriteSaveWire } from './SavesWire';
import type { CursorMode } from '../input/CursorMode';
import type { EnvironmentPatch } from '../render/EnvironmentPatch';
import { runtimeTime } from './RuntimeTime';
import { moveCharacter, type CharacterMovement } from './moveCharacter';
import type { OutCommand } from './StepInputWire';
import type { RuntimeWorld } from './RuntimeWorld';
import type { VibrateWire } from './VibrateWire';

export class RuntimeOutput implements EngineOutputBus {
  pendingCommands: OutCommand[] = [];

  pendingImpulses: (
    | { op: 'apply_impulse'; id: number; impulse: [number, number, number] }
    | { op: 'apply_impulse_2d'; id: number; impulse: [number, number] }
  )[] = [];

  readonly interpolation2d: InterpolationHistory<Vector2, [number, number]>;

  readonly interpolation3d: InterpolationHistory<Vector3, [number, number, number]>;

  readonly pendingInterpolationResets = new Set<number>();

  private nextSoundId = 1;

  inFixedUpdate = false;

  constructor(private readonly world: RuntimeWorld) {
    this.interpolation2d = new InterpolationHistory(world, interpolationSpace2d);
    this.interpolation3d = new InterpolationHistory(world, interpolationSpace3d);
  }

  private readonly resolveQueryEntity = (id: number): RuntimeEntity | undefined =>
    this.world.sync.entities.get(id) ?? this.world.destroyedDuringPhase.get(id);

  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): RayHit | null {
    validateRayOptions(options, this.world.collisionLayers);
    return intersectRay(from, direction, maxDistance, options, this.resolveQueryEntity);
  }

  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): ShapeHit | null {
    validateRayOptions(options, this.world.collisionLayers, 'Physics.castShape');
    return castShape(shape, from, direction, maxDistance, options, this.resolveQueryEntity);
  }

  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions): Entity[] {
    validateRayOptions(options, this.world.collisionLayers, 'Physics.intersectShape');
    return intersectShape(shape, position, options, this.resolveQueryEntity);
  }

  moveCharacter(
    entity: Entity,
    velocity: Vector3,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement {
    if (!this.inFixedUpdate) {
      throw new Error('CharacterBody3D.moveAndSlide works only in onFixedUpdate.');
    }
    return moveCharacter(entity, velocity, settings, this.resolveQueryEntity);
  }

  playAnimation(args: PlayAnimationWire): void {
    this.pendingCommands.push({ op: 'play_animation', ...args });
  }

  setAnimationLayer(args: SetAnimationLayerWire): void {
    this.pendingCommands.push({ op: 'set_animation_layer', ...args });
  }

  stopAnimation(args: StopAnimationWire): void {
    this.pendingCommands.push({ op: 'stop_animation', ...args });
  }

  setParticles(args: SetParticlesWire): void {
    this.pendingCommands.push({ op: 'set_particles', ...args });
  }

  clearParticles(args: ClearParticlesWire): void {
    this.pendingCommands.push({ op: 'clear_particles', ...args });
  }

  setParticleEmitter(args: SetParticleEmitterWire): void {
    this.pendingCommands.push({ op: 'set_particle_emitter', ...args });
  }

  burstParticles(args: BurstParticlesWire): void {
    this.pendingCommands.push({ op: 'burst_particles', ...args });
  }

  preloadAssets(paths: readonly string[]): void {
    this.pendingCommands.push({ op: 'preload', paths: [...paths] });
  }

  playSound(sound: PlaySoundWire): number {
    const id = this.nextSoundId;
    this.nextSoundId += 1;
    this.pendingCommands.push({ op: 'play_sound', id, ...sound });
    return id;
  }

  stopSound(id: number, fadeSeconds: number): void {
    this.pendingCommands.push({ op: 'stop_sound', id, fade_seconds: fadeSeconds });
  }

  setSoundVolume(id: number, volume: number, seconds: number): void {
    this.pendingCommands.push({ op: 'set_sound_volume', id, volume, seconds });
  }

  setAudioVolume(volume: number): void {
    this.pendingCommands.push({ op: 'set_audio_volume', volume });
  }

  setBus(change: SetBusWire): void {
    this.pendingCommands.push({ op: 'set_bus', ...change });
  }

  stopBus(bus: string, fadeSeconds: number): void {
    this.pendingCommands.push({ op: 'stop_bus', bus, fade_seconds: fadeSeconds });
  }

  setCamera2D(x: number, y: number, halfHeight?: number, layers?: ViewLayerSelection): void {
    this.pendingCommands.push({
      op: 'set_camera_2d',
      x,
      y,
      half_height: halfHeight ?? null,
      layers: layers ?? null,
    });
  }

  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
    layers?: ViewLayerSelection,
  ): void {
    this.pendingCommands.push({
      op: 'set_camera_3d',
      position: pos,
      target,
      fov_y_degrees: fovDegrees ?? null,
      layers: layers ?? null,
    });
  }

  setPostProcess(patch: PostProcessPatch): void {
    this.pendingCommands.push({
      op: 'set_post_process',
      bloom_intensity: patch.bloomIntensity ?? null,
      saturation: patch.saturation ?? null,
      exposure: patch.exposure ?? null,
      tonemap: patch.tonemap ?? null,
      vignette: patch.vignette ?? null,
    });
  }

  setEnvironment(patch: EnvironmentPatch): void {
    this.pendingCommands.push({
      op: 'set_environment',
      patch: {
        sky_light_intensity: patch.skyLightIntensity ?? null,
        sky_light_rotation: patch.skyLightRotation ?? null,
        sky: patch.sky === undefined ? null : wireSky(patch.sky),
        // A missing key keeps the file, and null removes it.
        ...(patch.skyLightFile === undefined
          ? {}
          : {
              sky_light_file: patch.skyLightFile && {
                diffuse: patch.skyLightFile.diffuse,
                specular: patch.skyLightFile.specular,
              },
            }),
      },
    });
  }

  setPaused(paused: boolean): void {
    this.pendingCommands.push({ op: 'set_paused', paused });
  }

  setCursor(mode: CursorMode, freeInMenus: boolean): void {
    this.pendingCommands.push({ op: 'set_cursor', mode, free_in_menus: freeInMenus });
  }

  vibrate(pulse: VibrateWire): void {
    this.pendingCommands.push({ op: 'vibrate', ...pulse });
  }

  stopVibration(): void {
    this.pendingCommands.push({ op: 'stop_vibration' });
  }

  setVibration(strength: number): void {
    this.pendingCommands.push({ op: 'set_vibration', strength });
  }

  setTextScale(scale: number): void {
    this.pendingCommands.push({ op: 'set_text_scale', scale });
  }

  saveSettings(): void {
    this.pendingCommands.push({ op: 'save_settings' });
  }

  resetSettings(): void {
    this.pendingCommands.push({ op: 'reset_settings' });
  }

  changeDisplay(command: DisplayCommandWire): void {
    this.pendingCommands.push(command);
  }

  writeSave(save: WriteSaveWire): void {
    this.pendingCommands.push({ op: 'write_save', ...save });
  }

  deleteSave(file: string, slot: string): void {
    this.pendingCommands.push({ op: 'delete_save', file, slot });
  }

  markSaveDamaged(mark: MarkSaveDamagedWire): void {
    this.pendingCommands.push({ op: 'mark_save_damaged', ...mark });
  }

  quit(): void {
    this.pendingCommands.push({ op: 'quit' });
  }

  canInterpolate(entity: RuntimeEntity | undefined): boolean {
    return (
      this.interpolation2d.canInterpolate(entity) || this.interpolation3d.canInterpolate(entity)
    );
  }

  interpolatedPosition2d(id: number): Vector2 | null {
    return this.interpolation2d.shownPosition(id, runtimeTime.fixedFraction);
  }

  interpolatedPosition(id: number): Vector3 | null {
    return this.interpolation3d.shownPosition(id, runtimeTime.fixedFraction);
  }

  resetPhysicsInterpolation2d(id: number): void {
    if (!this.interpolation2d.reset(id)) {
      throw new RangeError(
        `Physics2D.resetPhysicsInterpolation needs a moving root 2D body, such as a dynamic crate. It got entity ${id}.`,
      );
    }
    this.pendingInterpolationResets.add(id);
  }

  resetPhysicsInterpolation(id: number): void {
    if (!this.interpolation3d.reset(id)) {
      throw new RangeError(
        `Physics.resetPhysicsInterpolation needs a moving root 3D body, such as a dynamic crate. It got entity ${id}.`,
      );
    }
    this.pendingInterpolationResets.add(id);
  }

  applyImpulse(id: number, impulse: [number, number, number]): void {
    const entity = this.world.sync.entities.get(id);
    if (!entity || (!entity.hasTransform3d && !entity[engineData].collider3d)) {
      throw new RangeError(
        'Physics.applyImpulse needs a 3D entity, such as one with transform3d. ' +
          `It got entity ${id} with no 3D transform or collider.`,
      );
    }
    this.pendingImpulses.push({ op: 'apply_impulse', id, impulse });
  }

  applyImpulse2d(id: number, impulse: [number, number]): void {
    this.pendingImpulses.push({ op: 'apply_impulse_2d', id, impulse });
  }

  changeScene(path: string): void {
    this.pendingCommands.push({ op: 'change_scene', path });
  }

  setShadowMarkers(id: number, patch: ShadowMarkerPatch): void {
    this.pendingCommands.push({
      op: 'set_shadow_markers',
      id,
      patch: {
        not_shadow_caster: patch.notShadowCaster,
        not_shadow_receiver: patch.notShadowReceiver,
      },
    });
  }

  log(message: string): void {
    this.pendingCommands.push({ op: 'log', message: String(message) });
  }
}
