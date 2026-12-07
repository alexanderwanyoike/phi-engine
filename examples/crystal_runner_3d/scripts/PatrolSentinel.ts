import { Time } from 'phi-engine/game';
import { Quaternion, Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { HoverCraftController } from './HoverCraftController';

export class PatrolSentinel extends Component {
  public originX = 0;

  public originZ = 0;

  public axisX = 1;

  public axisZ = 0;

  public patrolRange = 6.0;

  public speed = 1.5;

  public phase = 0;

  override onFixedUpdate(_dt: number): void {
    const playerEntity = this.scene.findByName('PlayerCraft');
    const level = playerEntity?.getComponent(HoverCraftController)?.level ?? 1;
    const rate = this.speed * (1.0 + (level - 1) * 0.14);
    const offset = Math.sin(Time.elapsed * rate + this.phase) * this.patrolRange;
    this.transform3d.x = this.originX + this.axisX * offset;
    this.transform3d.z = this.originZ + this.axisZ * offset;

    if (!playerEntity) return;
    const dx = playerEntity.transform3d.x - this.transform3d.x;
    const dz = playerEntity.transform3d.z - this.transform3d.z;
    const horizDist = Math.hypot(dx, dz);
    const playerLowEnough = playerEntity.transform3d.y < 2.6;
    if (horizDist < 1.45 && playerLowEnough) {
      const norm = horizDist > 0.01 ? horizDist : 1;
      playerEntity.getComponent(HoverCraftController)?.takeHit(dx / norm, dz / norm);
    }
  }

  override onUpdate(dt: number): void {
    const turn = Quaternion.fromAxisAngle(Vector3.Up, 1.4 * dt);
    this.transform3d.rotation = turn.multiply(this.transform3d.rotation);
  }
}
