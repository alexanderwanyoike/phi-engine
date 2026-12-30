import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import type { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';

/** The child that shows the crystal. It pulses, so the body of the crystal keeps one size. */
export const CRYSTAL_SPRITE = 'CrystalSprite';

/** The size of the sensor of a crystal, in world units. */
export const CRYSTAL_RADIUS = 0.25;

/** The distance from the player at which the pull of a crystal starts. */
export const MAGNET_RADIUS = 4.6;

export class XpCrystal extends Component {
  public phase = 0;

  /** Moves the crystal toward `target` for one step. The pull is stronger near the target. */
  public pull(target: Vector2, dt: number): void {
    const dx = target.x - this.transform2d.x;
    const dy = target.y - this.transform2d.y;
    const dist = Math.hypot(dx, dy);
    if (dist < MAGNET_RADIUS && dist > 0.01) {
      const pull = (MAGNET_RADIUS - dist) * 3.8;
      this.transform2d.translate((dx / dist) * pull * dt, (dy / dist) * pull * dt);
    }
  }

  public collect(): void {
    Audio.play(EFFECT_SOUNDS.pickup, { bus: 'effects' });
    this.entity.destroy();
  }

  override onUpdate(_dt: number): void {
    const sprite = this.entity.findChild(CRYSTAL_SPRITE);
    if (!sprite) return;
    const pulse = 0.254 + 0.057 * Math.sin(Time.elapsed * 6.0 + this.phase);
    sprite.transform2d.setScale(pulse);
    sprite.transform2d.rotation = Time.elapsed * 2.4 + this.phase;
  }
}
