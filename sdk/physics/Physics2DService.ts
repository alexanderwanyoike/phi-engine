import type { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';

export interface Physics2DService {
  /** Applies an impulse on the next fixed step, unless the body is gone or no longer dynamic. */
  applyImpulse(entity: Entity, impulse: Vector2): void;
}
