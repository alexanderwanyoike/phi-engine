import { Component } from 'phi-engine/scene';
import { Hittable } from './Hittable';

export class Projectile extends Component {
  public vx = 0;

  public vy = 0;

  public life = 1.4;

  public damage = 1;

  override onFixedUpdate(dt: number): void {
    this.transform2d.translate(this.vx * dt, this.vy * dt);
    this.life -= dt;
    if (this.life <= 0) {
      this.entity.destroy();
      return;
    }

    for (const enemyEntity of this.scene.findByTag('enemy')) {
      const enemy = enemyEntity.getComponent(Hittable);
      const dist = this.transform2d.position.distanceTo(enemyEntity.transform2d.position);
      if (enemy && dist < enemy.radius + 0.35) {
        enemy.takeDamage(this.damage);
        this.entity.destroy();
        return;
      }
    }
  }
}
