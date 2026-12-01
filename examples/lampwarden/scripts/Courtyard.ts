import { Component, Vector2 } from "../../../sdk";

interface Box {
  minX: number;
  maxX: number;
  minZ: number;
  maxZ: number;
}

/**
 * Keeps characters out of each entity with the "solid" tag.
 * Solid entities must not be rotated, because their boxes follow the world axes.
 */
export class Courtyard extends Component {
  private boxes: Box[] = [];

  override onStart(): void {
    this.boxes = this.scene.findByTag("solid").map(({ transform3d: t }) => ({
      minX: t.x - t.scaleX / 2,
      maxX: t.x + t.scaleX / 2,
      minZ: t.z - t.scaleZ / 2,
      maxZ: t.z + t.scaleZ / 2,
    }));
  }

  /** Returns the nearest position where a circle does not touch a solid entity. */
  resolve(x: number, z: number, radius: number): Vector2 {
    const position = new Vector2(x, z);
    for (const box of this.boxes) {
      Courtyard.pushOut(position, radius, box);
    }
    return position;
  }

  private static pushOut(position: Vector2, radius: number, box: Box): void {
    const nearestX = Math.min(Math.max(position.x, box.minX), box.maxX);
    const nearestZ = Math.min(Math.max(position.y, box.minZ), box.maxZ);
    const offset = new Vector2(position.x - nearestX, position.y - nearestZ);
    const distance = offset.length();

    if (distance >= radius) return;
    if (distance > 0) {
      position.x = nearestX + (offset.x / distance) * radius;
      position.y = nearestZ + (offset.y / distance) * radius;
      return;
    }

    const exits = [
      { depth: position.x - box.minX, apply: () => { position.x = box.minX - radius; } },
      { depth: box.maxX - position.x, apply: () => { position.x = box.maxX + radius; } },
      { depth: position.y - box.minZ, apply: () => { position.y = box.minZ - radius; } },
      { depth: box.maxZ - position.y, apply: () => { position.y = box.maxZ + radius; } },
    ];
    exits.reduce((nearest, exit) => (exit.depth < nearest.depth ? exit : nearest)).apply();
  }
}
