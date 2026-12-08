import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';

export interface PhysicsService {
  /** Applies an impulse to a dynamic 3D body on the next fixed step. */
  applyImpulse(entity: Entity, impulse: Vector3): void;
}
