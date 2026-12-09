import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';

/** A surface that the character hit in its last move. */
export interface SlideCollision3D {
  readonly entity: Entity;
  readonly point: Vector3;
  readonly normal: Vector3;
}
