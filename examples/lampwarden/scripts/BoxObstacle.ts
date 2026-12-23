import { Vector2 } from 'phi-engine/math';
import type { WorldTransform3D } from 'phi-engine/scene';
import type { Obstacle } from './Obstacle';

/** A box that follows the world axes. Its entity must not be rotated. */
export class BoxObstacle implements Obstacle {
  private readonly minX: number;

  private readonly maxX: number;

  private readonly minZ: number;

  private readonly maxZ: number;

  constructor({ position, scale }: WorldTransform3D) {
    this.minX = position.x - scale.x / 2;
    this.maxX = position.x + scale.x / 2;
    this.minZ = position.z - scale.z / 2;
    this.maxZ = position.z + scale.z / 2;
  }

  pushOut(position: Vector2, radius: number): Vector2 {
    const nearestX = Math.min(Math.max(position.x, this.minX), this.maxX);
    const nearestZ = Math.min(Math.max(position.y, this.minZ), this.maxZ);
    const offsetX = position.x - nearestX;
    const offsetZ = position.y - nearestZ;
    const distance = Math.hypot(offsetX, offsetZ);

    if (distance === 0) return this.pushOutOfInside(position, radius);
    if (distance < radius) {
      return new Vector2(
        nearestX + (offsetX / distance) * radius,
        nearestZ + (offsetZ / distance) * radius,
      );
    }
    return position;
  }

  private pushOutOfInside(position: Vector2, radius: number): Vector2 {
    const toMinX = position.x - this.minX;
    const toMaxX = this.maxX - position.x;
    const toMinZ = position.y - this.minZ;
    const toMaxZ = this.maxZ - position.y;
    const nearest = Math.min(toMinX, toMaxX, toMinZ, toMaxZ);

    if (nearest === toMinX) return new Vector2(this.minX - radius, position.y);
    if (nearest === toMaxX) return new Vector2(this.maxX + radius, position.y);
    if (nearest === toMinZ) return new Vector2(position.x, this.minZ - radius);
    return new Vector2(position.x, this.maxZ + radius);
  }
}
