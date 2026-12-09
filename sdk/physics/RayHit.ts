import type { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';

export interface RayHit {
  readonly entity: Entity;
  readonly point: Vector3;
  readonly normal: Vector3;
  readonly distance: number;
}
