import type { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';

export interface Physics2DService {
  /** Gives the render position of a moving root 2D body, or null. */
  interpolatedPosition(entity: Entity): Vector2 | null;

  /**
   * Sets both interpolation poses to the current position and rotation. Call it after a teleport,
   * or the picture goes from the old place to the new place in one fixed step.
   */
  resetPhysicsInterpolation(entity: Entity): void;

  /** Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic. */
  applyImpulse(entity: Entity, impulse: Vector2): void;
}
