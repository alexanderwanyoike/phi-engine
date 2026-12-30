import type { Vector2 } from '../math/Vector2';
import type { Entity } from '../scene/Entity';

export interface RayHit2D {
  readonly entity: Entity;
  readonly point: Vector2;
  readonly normal: Vector2;
  readonly distance: number;
}
