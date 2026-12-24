import { Audio } from 'phi-engine/audio';
import { Color } from 'phi-engine/math';
import type { Entity } from 'phi-engine/scene';
import { Sprite2D } from 'phi-engine/scene';
import { spawnCrystal } from './crystals';
import { EFFECT_SOUNDS } from './effectSounds';
import { Hittable } from './Hittable';
import { spawnHitBurst } from './hitBurst';
import { PlayerController } from './PlayerController';

export class EnemyChaser extends Hittable {
  public kind: 'swarmer' | 'tank' = 'swarmer';

  public hp = 1;

  public speed = 4.2;

  public scoreValue = 10;

  private hitFlash = 0;

  /** The enter and the exit of the player set it. While it is set, each step gives damage. */
  private touchingPlayer = false;

  public override takeDamage(amount: number): void {
    // Two bolts can enter in one step, before the destroy of the first kill ends.
    if (this.hp <= 0) return;
    this.hp -= amount;
    this.hitFlash = 0.1;
    if (this.hp <= 0) {
      const player = this.scene.findByName('Player')?.getComponent(PlayerController);
      player?.addScore(this.scoreValue);
      player?.addCameraShake(this.kind === 'tank' ? 0.35 : 0.18);
      Audio.play(EFFECT_SOUNDS.explosion, { bus: 'effects' });
      this.entity.destroy();
    } else {
      Audio.play(EFFECT_SOUNDS.hit, { bus: 'effects' });
    }
  }

  override onFixedUpdate(dt: number): void {
    const playerEntity = this.scene.findByName('Player');
    if (!playerEntity) return;

    const dx = playerEntity.transform2d.x - this.transform2d.x;
    const dy = playerEntity.transform2d.y - this.transform2d.y;
    const dist = Math.hypot(dx, dy) || 1;
    this.transform2d.translate((dx / dist) * this.speed * dt, (dy / dist) * this.speed * dt);
    // A turn between two fixed steps is a teleport for physics.
    this.transform2d.rotation += (this.kind === 'tank' ? 1.1 : 3.2) * dt;

    if (this.touchingPlayer) {
      playerEntity.getComponent(PlayerController)?.applyDamage(1);
    }
  }

  override onTriggerEnter(other: Entity): void {
    if (other.tag === 'player') this.touchingPlayer = true;
  }

  override onTriggerExit(other: Entity): void {
    if (other.tag === 'player') this.touchingPlayer = false;
  }

  override onUpdate(dt: number): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) return;

    if (this.hitFlash > 0) {
      this.hitFlash -= dt;
      sprite.color = Color.White.clone();
      sprite.emissive = 5.0;
    } else if (this.kind === 'tank') {
      sprite.color = Color.NEON_ORANGE.clone();
      sprite.emissive = 2.8;
    } else {
      sprite.color = Color.NEON_MAGENTA.clone();
      sprite.emissive = 3.1;
    }
  }

  override onDestroy(): void {
    const burstColor = this.kind === 'tank' ? Color.NEON_ORANGE : Color.NEON_MAGENTA;
    spawnHitBurst(
      this.scene,
      this.transform2d.x,
      this.transform2d.y,
      burstColor,
      this.kind === 'tank' ? 8 : 5,
    );
    const { x, y } = this.transform2d;
    spawnCrystal(this.scene, x, y, x + y, 3.5);
  }
}
