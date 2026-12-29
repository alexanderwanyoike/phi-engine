import type { ColliderShape3D } from './ColliderShape3D';
import type { ShapeHit } from './ShapeHit';
import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import type { RayHit } from './RayHit';
import type { RayOptions } from './RayOptions';

export interface PhysicsService {
  /** Gives the first hit in the query direction, or null. */
  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options?: RayOptions,
  ): RayHit | null;

  /** Gives the render position of a moving root 3D body, or null. */
  interpolatedPosition(entity: Entity): Vector3 | null;
  /**
   * Sets both interpolation poses to the current position and rotation. Call it after a teleport,
   * or the picture goes from the old place to the new place in one fixed step.
   * The kinematic bodies below the entity teleport with it, so they get no velocity from the jump.
   * Without the call, a move of a kinematic body or a character in `onFixedUpdate` throws a body
   * that touches the old place.
   *
   * The entity must be a moving root body, a character below a parent or a dynamic body on an
   * enabled joint. A character goes with its parent only if you reset the two.
   */
  resetPhysicsInterpolation(entity: Entity): void;
  /** Gives the first hit of the moving shape, or null. */
  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options?: RayOptions,
  ): ShapeHit | null;

  /** Gives the entities that overlap the shape in entity index order. */
  intersectShape(shape: ColliderShape3D, position: Vector3, options?: RayOptions): Entity[];

  /**
   * Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic.
   * `at` is a point in the world, such as the point of a ray hit. A point away from the centre of
   * mass also turns the body. Without it, the impulse acts at the centre of mass.
   */
  applyImpulse(entity: Entity, impulse: Vector3, at?: Vector3): void;
}
