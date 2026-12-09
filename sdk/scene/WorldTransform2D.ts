import type { Vector2 } from '../math/Vector2';

export interface WorldTransform2D {
  readonly position: Readonly<Vector2>;
  readonly rotation: number;
  readonly scale: Readonly<Vector2>;
  readonly z: number;
}
