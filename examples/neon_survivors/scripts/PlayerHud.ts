import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Bar, Column, Layer, Row, Text, Theme } from 'phi-engine/ui';
import { PlayerController } from './PlayerController';

// Interface colours are sRGB, as in CSS.
const HEALTHY = new Color(0.18, 0.88, 0.65);
const LOW_HEALTH = new Color(1.0, 0.33, 0.38);
const EXPERIENCE = new Color(0.45, 0.95, 0.4);
const DASH = new Color(0.3, 0.86, 1.0);

/** Shows the health, the level, the dash and the score of the player on its entity. */
export class PlayerHud extends Component {
  private player!: PlayerController;

  private health!: Bar;

  private healthText!: Text;

  private experience!: Bar;

  private levelText!: Text;

  private dash!: Bar;

  private score!: Text;

  override onStart(): void {
    const player = this.getComponent(PlayerController);
    if (!player) {
      throw new Error('PlayerHud needs a PlayerController on its entity');
    }
    this.player = player;

    this.health = new Bar({ width: 200 });
    this.healthText = new Text('');
    this.experience = new Bar({ width: 200, fill: EXPERIENCE });
    this.levelText = new Text('');
    this.dash = new Bar({ width: 200, fill: DASH });
    this.score = new Text('', { size: 'heading' });
    const line = (bar: Bar, label: Text) => new Row({ align: 'center', gap: 12 }, [bar, label]);
    this.ui.add(
      new Layer({ anchor: 'top-left' }, [
        new Column({ padding: 16, gap: 10, background: Theme.panel }, [
          this.score,
          line(this.health, this.healthText),
          line(this.experience, this.levelText),
          line(this.dash, new Text('Dash')),
        ]),
      ]),
    );
    this.show();
  }

  override onUpdate(): void {
    this.show();
  }

  private show(): void {
    const { hp, maxHp, level, xp, score } = this.player;
    const health = hp / Math.max(1, maxHp);
    this.health.value = health;
    this.health.fill = health > 0.35 ? HEALTHY : LOW_HEALTH;
    this.healthText.text = `HP ${hp}/${maxHp}`;
    this.experience.value = xp / this.player.xpToNextLevel;
    this.levelText.text = `Level ${level}`;
    this.dash.value = this.player.dashCharge;
    this.score.text = `Score ${score}`;
  }
}
