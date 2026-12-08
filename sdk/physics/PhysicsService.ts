import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';

export interface PhysicsService {
  /** Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic. */
  applyImpulse(entity: Entity, impulse: Vector3): void;
}
