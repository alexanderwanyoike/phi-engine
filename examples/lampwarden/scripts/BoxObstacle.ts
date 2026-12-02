import type { Transform3D, Vector2 } from 'phi-engine';
import type { Obstacle } from './Obstacle';

/** A box that follows the world axes. Its entity must not be rotated. */
export class BoxObstacle implements Obstacle {
  private readonly minX: number;

  private readonly maxX: number;

  private readonly minZ: number;

  private readonly maxZ: number;

  constructor({ x, z, scaleX, scaleZ }: Transform3D) {
    this.minX = x - scaleX / 2;
    this.maxX = x + scaleX / 2;
    this.minZ = z - scaleZ / 2;
    this.maxZ = z + scaleZ / 2;
  }

  pushOut(position: Vector2, radius: number): void {
    const nearestX = Math.min(Math.max(position.x, this.minX), this.maxX);
    const nearestZ = Math.min(Math.max(position.y, this.minZ), this.maxZ);
    const offsetX = position.x - nearestX;
    const offsetZ = position.y - nearestZ;
    const distance = Math.hypot(offsetX, offsetZ);

    if (distance === 0) {
      this.pushOutOfInside(position, radius);
    } else if (distance < radius) {
      position.x = nearestX + (offsetX / distance) * radius;
      position.y = nearestZ + (offsetZ / distance) * radius;
    }
  }

  private pushOutOfInside(position: Vector2, radius: number): void {
    const toMinX = position.x - this.minX;
    const toMaxX = this.maxX - position.x;
    const toMinZ = position.y - this.minZ;
    const toMaxZ = this.maxZ - position.y;
    const nearest = Math.min(toMinX, toMaxX, toMinZ, toMaxZ);

    if (nearest === toMinX) position.x = this.minX - radius;
    else if (nearest === toMaxX) position.x = this.maxX + radius;
    else if (nearest === toMinZ) position.y = this.minZ - radius;
    else position.y = this.maxZ + radius;
  }
}
