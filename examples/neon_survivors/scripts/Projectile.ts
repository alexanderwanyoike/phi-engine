import type { Entity } from 'phi-engine/scene';
import { Component } from 'phi-engine/scene';
import { Hittable } from './Hittable';

export class Projectile extends Component {
  public vx = 0;

  public vy = 0;

  public life = 1.4;

  public damage = 1;

  private moving = false;

  /** A bolt can enter two enemies in one step, and its destroy can wait for the end of it. */
  private used = false;

  override onFixedUpdate(dt: number): void {
    // A sensor finds an overlap only at the end of a step. A bolt that starts inside an enemy
    // stays one step, so that it does not leave the enemy before its sensor finds it.
    if (!this.moving) {
      this.moving = true;
      return;
    }
    this.transform2d.translate(this.vx * dt, this.vy * dt);
    this.life -= dt;
    if (this.life <= 0) {
      this.entity.destroy();
    }
  }

  override onTriggerEnter(other: Entity): void {
    const target = other.getComponent(Hittable);
    if (this.used || !target) return;
    this.used = true;
    target.takeDamage(this.damage);
    this.entity.destroy();
  }
}
