import type { Vector2 } from "../../../sdk";

/** An area on the ground that characters cannot enter. */
export interface Obstacle {
  /** Moves a circle with this position and radius out of the area. */
  pushOut(position: Vector2, radius: number): void;
}
