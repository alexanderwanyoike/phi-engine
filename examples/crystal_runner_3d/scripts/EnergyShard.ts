import { Time } from 'phi-engine/game';
import { Quaternion, Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { HoverCraftController } from './HoverCraftController';

export class EnergyShard extends Component {
  public baseY = 1.6;

  public phase = 0;

  public points = 10;

  public arenaHalfSize = 11.5;

  private seed = 91823;

  private rand(): number {
    // The product stays below 2 ** 53, so the remainder is exact.
    this.seed = (this.seed * 1664525 + 1013904223) % 4294967296;
    return this.seed / 4294967296;
  }

  override onStart(): void {
    this.seed =
      Math.floor(
        (Math.abs(this.transform3d.x) * 97 + Math.abs(this.transform3d.z) * 131 + 17) * 100,
      ) % 4294967296;
  }

  override onFixedUpdate(_dt: number): void {
    const playerEntity = this.scene.findByName('PlayerCraft');
    if (!playerEntity) return;

    const dist = this.transform3d.position.distanceTo(playerEntity.transform3d.position);
    if (dist < 1.65) {
      playerEntity.getComponent(HoverCraftController)?.collectShard(this.points);
      // Relocate shard to a fresh spot across the 3D arena
      const rx = (this.rand() * 2 - 1) * this.arenaHalfSize;
      const rz = (this.rand() * 2 - 1) * this.arenaHalfSize;
      this.transform3d.x = rx;
      this.transform3d.z = rz;
    }
  }

  override onUpdate(dt: number): void {
    const turn = Quaternion.fromAxisAngle(Vector3.Up, 2.2 * dt);
    this.transform3d.rotation = turn.multiply(this.transform3d.rotation);
    this.transform3d.y = this.baseY + Math.sin(Time.elapsed * 3.2 + this.phase) * 0.35;
  }
}
