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

  /** Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic. */
  applyImpulse(entity: Entity, impulse: Vector3): void;
}
