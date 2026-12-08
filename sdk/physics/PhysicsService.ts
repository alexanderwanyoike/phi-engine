import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';

export interface PhysicsService {
  /** Gives the render position of a moving root 3D body, or null. */
  interpolatedPosition(entity: Entity): Vector3 | null;
  /** Sets both interpolation poses to the current position and rotation. */
  resetPhysicsInterpolation(entity: Entity): void;

  /** Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic. */
  applyImpulse(entity: Entity, impulse: Vector3): void;
}
