import { Vector2 } from 'phi-engine/math';
import type { WorldTransform3D } from 'phi-engine/scene';
import type { Obstacle } from './Obstacle';

export class RoundObstacle implements Obstacle {
  private readonly x: number;

  private readonly z: number;

  private readonly radius: number;

  constructor({ position, scale }: WorldTransform3D) {
    this.x = position.x;
    this.z = position.z;
    this.radius = Math.max(scale.x, scale.z) / 2;
  }

  pushOut(position: Vector2, radius: number): Vector2 {
    const offsetX = position.x - this.x;
    const offsetZ = position.y - this.z;
    const distance = Math.hypot(offsetX, offsetZ);
    const clearDistance = this.radius + radius;
    if (distance >= clearDistance) return position;

    // At the exact center, each direction is equally near, so this uses the x axis.
    const directionX = distance > 0 ? offsetX / distance : 1;
    const directionZ = distance > 0 ? offsetZ / distance : 0;
    return new Vector2(this.x + directionX * clearDistance, this.z + directionZ * clearDistance);
  }
}
