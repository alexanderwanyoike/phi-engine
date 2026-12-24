import type { ColliderShape3D } from './ColliderShape3D';
import type { ShapeHit } from './ShapeHit';
import type { CharacterBodyOptions } from './CharacterBodyOptions';
import type { Vector3 } from '../math/Vector3';
import type { CharacterMovement } from '../runtime/moveCharacter';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { Body2D } from './Body2D';
import { CharacterBody2D } from './CharacterBody2D';
import { checkImpulse } from './checkImpulse';
import type { PhysicsService } from './PhysicsService';
import type { RayHit } from './RayHit';
import type { RayOptions } from './RayOptions';
import { wrongDimensionError } from './wrongDimensionError';

export class RuntimePhysics implements PhysicsService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions = {},
  ): RayHit | null {
    if (!this.bus) throw new Error('Physics.intersectRay needs an active physics script phase.');
    return this.bus.queries3d.intersectRay(from, direction, maxDistance, options);
  }

  interpolatedPosition(entity: Entity): Vector3 | null {
    return this.bus?.interpolatedPosition(entity.id) ?? null;
  }

  resetPhysicsInterpolation(entity: Entity): void {
    if (entity.get(Body2D) ?? entity.get(CharacterBody2D)) {
      throw wrongDimensionError('Physics', 'resetPhysicsInterpolation', entity);
    }
    this.bus?.resetPhysicsInterpolation(entity.id);
  }

  moveCharacter(
    entity: Entity,
    velocity: Vector3,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement {
    if (!this.bus)
      throw new Error('CharacterBody3D.moveAndSlide needs an active physics script phase.');
    return this.bus.moveCharacter(entity, velocity, settings);
  }

  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions = {},
  ): ShapeHit | null {
    if (!this.bus) throw new Error('Physics.castShape needs an active physics script phase.');
    return this.bus.queries3d.castShape(shape, from, direction, maxDistance, options);
  }

  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions = {}): Entity[] {
    if (!this.bus) throw new Error('Physics.intersectShape needs an active physics script phase.');
    return this.bus.queries3d.intersectShape(shape, position, options);
  }

  /** Applies an impulse to a dynamic 3D body on the next fixed step. */
  applyImpulse(entity: Entity, impulse: Vector3): void {
    const numbers: [number, number, number] = [impulse.x, impulse.y, impulse.z];
    checkImpulse('Physics', entity, numbers);
    this.bus?.applyImpulse(entity.id, numbers);
  }
}
