import { Component, type Entity, Vector2 } from "../../../sdk";
import { BoxObstacle } from "./BoxObstacle";
import type { Obstacle } from "./Obstacle";
import { RoundObstacle } from "./RoundObstacle";

/** Keeps characters out of each entity with the "solid" tag. */
export class Courtyard extends Component {
  private obstacles: Obstacle[] = [];

  override onStart(): void {
    this.obstacles = this.scene.findByTag("solid").map(Courtyard.toObstacle);
  }

  /** Returns the nearest position where a circle does not touch a solid entity. */
  resolve(x: number, z: number, radius: number): Vector2 {
    const position = new Vector2(x, z);
    this.obstacles.forEach((obstacle) => obstacle.pushOut(position, radius));
    return position;
  }

  private static toObstacle({ mesh3d, transform3d }: Entity): Obstacle {
    return mesh3d?.shape === "cylinder"
      ? new RoundObstacle(transform3d)
      : new BoxObstacle(transform3d);
  }
}
