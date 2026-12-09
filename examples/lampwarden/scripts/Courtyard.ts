import { Vector2 } from 'phi-engine/math';
import { Component, Mesh3D, type Entity } from 'phi-engine/scene';
import { BoxObstacle } from './BoxObstacle';
import type { Obstacle } from './Obstacle';
import { RoundObstacle } from './RoundObstacle';

/** Keeps characters out of each entity with the "solid" tag. */
export class Courtyard extends Component {
  private obstacles: Obstacle[] = [];

  override onStart(): void {
    this.obstacles = this.scene.findByTag('solid').map((entity) => Courtyard.toObstacle(entity));
  }

  /** Moves a circle out of each solid entity, one entity at a time. */
  resolve(x: number, z: number, radius: number): Vector2 {
    return this.obstacles.reduce(
      (position, obstacle) => obstacle.pushOut(position, radius),
      new Vector2(x, z),
    );
  }

  private static toObstacle(entity: Entity): Obstacle {
    const { transform3d } = entity;
    return entity.get(Mesh3D)?.shape === 'cylinder'
      ? new RoundObstacle(transform3d)
      : new BoxObstacle(transform3d);
  }
}
