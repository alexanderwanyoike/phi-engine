import type { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';

/** A surface that the 2D character hit in its last move. */
export interface SlideCollision2D {
  readonly entity: Entity;
  readonly point: Vector2;
  readonly normal: Vector2;
}
