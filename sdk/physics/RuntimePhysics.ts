import type { ColliderShape3D } from './ColliderShape3D';
import type { ShapeHit } from './ShapeHit';
import type { CharacterBodyOptions } from './CharacterBodyOptions';
import type { Vector3 } from '../math/Vector3';
import type { CharacterMovement } from '../runtime/moveCharacter';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { Body3D } from './Body3D';
import { Collider2D } from './Collider2D';
import type { PhysicsService } from './PhysicsService';
import type { RayHit } from './RayHit';
import type { RayOptions } from './RayOptions';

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
    return this.bus.intersectRay(from, direction, maxDistance, options);
  }

  interpolatedPosition(entity: Entity): Vector3 | null {
    return this.bus?.interpolatedPosition(entity.id) ?? null;
  }

  resetPhysicsInterpolation(entity: Entity): void {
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
    return this.bus.castShape(shape, from, direction, maxDistance, options);
  }

  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions = {}): Entity[] {
    if (!this.bus) throw new Error('Physics.intersectShape needs an active physics script phase.');
    return this.bus.intersectShape(shape, position, options);
  }

  /** Applies an impulse to a dynamic 3D body on the next fixed step. */
  applyImpulse(entity: Entity, impulse: Vector3): void {
    const body = entity.get(Body3D);
    const collider2d = entity.get(Collider2D) !== null;
    if (!entity.isAlive || body?.kind !== 'dynamic' || collider2d) {
      throw new RangeError(
        "Physics.applyImpulse needs a live 3D entity, such as a crate with Body3D.kind = 'dynamic'. " +
          `It got entity ${entity.id} (body ${body?.kind ?? 'none'}, live ${entity.isAlive}, collider2d ${collider2d}).`,
      );
    }
    const numbers = impulse.toArray();
    if (!numbers.every((number) => Number.isFinite(Math.fround(number)))) {
      throw new RangeError(
        'Physics.applyImpulse needs a finite Vector3, such as new Vector3(0, 1, 0). ' +
          `It got (${numbers.join(', ')}).`,
      );
    }
    this.bus?.applyImpulse(entity.id, numbers);
  }
}
