import type { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';
import type { ColliderShape2D } from './ColliderShape2D';
import type { RayHit2D } from './RayHit2D';
import type { RayOptions } from './RayOptions';
import type { ShapeHit2D } from './ShapeHit2D';

export interface Physics2DService {
  /** Gives the first 2D collider in the query direction, or null. */
  intersectRay(
    from: Vector2,
    direction: Vector2,
    maxDistance: number,
    options?: RayOptions,
  ): RayHit2D | null;

  /** Gives the first 2D collider that the moving shape hits, or null. */
  castShape(
    shape: ColliderShape2D,
    from: Vector2,
    direction: Vector2,
    maxDistance: number,
    options?: RayOptions,
  ): ShapeHit2D | null;

  /** Gives the entities with a 2D collider that overlap the shape, in entity index order. */
  intersectShape(shape: ColliderShape2D, position: Vector2, options?: RayOptions): Entity[];

  /** Gives the render position of a moving root 2D body, or null. */
  interpolatedPosition(entity: Entity): Vector2 | null;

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

  /**
   * Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic.
   * `at` is a point in the world, such as the point of a ray hit. A point away from the centre of
   * mass also turns the body. Without it, the impulse acts at the centre of mass.
   */
  applyImpulse(entity: Entity, impulse: Vector2, at?: Vector2): void;
}
