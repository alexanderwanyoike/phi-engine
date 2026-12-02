import type { Vector2 } from 'phi-engine/math';

/** An area on the ground that characters cannot enter. */
export interface Obstacle {
  /** Returns the position of a circle with this position and radius, out of the area. */
  pushOut(position: Vector2, radius: number): Vector2;
}
