import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Component } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';
import { PlayerController } from './PlayerController';

/** The child that shows the crystal. It pulses, so the body of the crystal keeps one size. */
export const CRYSTAL_SPRITE = 'CrystalSprite';

export class XpCrystal extends Component {
  public magnetRadius = 4.6;

  public pickupRadius = 0.9;

  public phase = 0;

  override onFixedUpdate(dt: number): void {
    const playerEntity = this.scene.findByName('Player');
    if (!playerEntity) return;

    const dx = playerEntity.transform2d.x - this.transform2d.x;
    const dy = playerEntity.transform2d.y - this.transform2d.y;
    const dist = Math.hypot(dx, dy);

    if (dist < this.magnetRadius && dist > 0.01) {
      const pull = (this.magnetRadius - dist) * 3.8;
      this.transform2d.translate((dx / dist) * pull * dt, (dy / dist) * pull * dt);
    }

    if (dist < this.pickupRadius) {
      const player = playerEntity.getComponent(PlayerController);
      player?.grantXp(1);
      Audio.play(EFFECT_SOUNDS.pickup, { bus: 'effects' });
      this.entity.destroy();
    }
  }

  override onUpdate(_dt: number): void {
    const sprite = this.entity.findChild(CRYSTAL_SPRITE);
    if (!sprite) return;
    const pulse = 0.31 + 0.07 * Math.sin(Time.elapsed * 6.0 + this.phase);
    sprite.transform2d.setScale(pulse);
    sprite.transform2d.rotation = Time.elapsed * 2.4 + this.phase;
  }
}
