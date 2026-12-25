import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Bar, Column, type ContainerOptions, Image, Layer, Row, Text, Theme } from 'phi-engine/ui';
import { bestScore } from './bestScore';
import { LevelUpCallout } from './LevelUpCallout';
import { NeonMagenta } from './palette';
import { PlayerController } from './PlayerController';

const HEALTHY = new Color(0.18, 0.88, 0.65);
const LOW_HEALTH = new Color(1.0, 0.33, 0.38);
const EXPERIENCE = new Color(0.45, 0.95, 0.4);
const DASH = new Color(0.3, 0.86, 1.0);
/** The bar shows the low health colour at this share of the health or less. */
const LOW_HEALTH_SHARE = 0.35;
/** A row of a bar or icons with its label. */
const LINE: ContainerOptions = { align: 'center', gap: 12 };

// #region score
/** The score is white with a thin neon outline, so it shows clearly over the panel. */
function scoreText(): Text {
  return new Text('', {
    size: 32,
    color: Color.White,
    outline: { width: 2, color: NeonMagenta },
  });
}
// #endregion score

/**
 * Shows the health, the level, the dash, the score and the best score of the player on its entity,
 * and a callout after each level up.
 */
export class PlayerHud extends Component {
  private player!: PlayerController;

  private health!: Bar;

  private healthText!: Text;

  private experience!: Bar;

  private levelText!: Text;

  private dash!: Bar;

  private scoreText!: Text;

  private bestText!: Text;

  private readonly levelUp = new LevelUpCallout();

  private shownLevel = 0;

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
    this.scoreText = scoreText();
    this.bestText = new Text('');
    this.ui.add(
      new Layer({ anchor: 'top-left' }, [
        new Column({ padding: 16, gap: 10, background: Theme.panel }, [
          this.scoreText,
          this.bestText,
          new Row(LINE, [this.health, this.healthText]),
          new Row(LINE, [this.experience, this.levelText]),
          new Row(LINE, [this.dash, new Text('Dash')]),
        ]),
      ]),
    );
    this.ui.add(
      new Layer({ anchor: 'top-right' }, [
        new Column({ padding: 8, background: Theme.panel }, [
          new Image(
            { renderTexture: 'minimap' },
            { width: 224, height: 224, tint: new Color(0.8, 0.84, 0.88, 0.9) },
          ),
        ]),
      ]),
    );
    this.ui.add(this.levelUp.layer);
    this.shownLevel = this.player.level;
    this.show();
  }

  override onUpdate(dt: number): void {
    this.show();
    this.levelUp.update(dt);
  }

  private show(): void {
    const { hp, maxHp, level, xp, xpToNextLevel, dashCharge, score } = this.player;
    const health = hp / Math.max(1, maxHp);
    this.health.value = health;
    this.health.fill = health > LOW_HEALTH_SHARE ? HEALTHY : LOW_HEALTH;
    this.healthText.text = `HP ${hp}/${maxHp}`;
    this.experience.value = xp / xpToNextLevel;
    this.levelText.text = `Level ${level}`;
    this.dash.value = dashCharge;
    this.scoreText.text = `Score ${score}`;
    this.bestText.text = `Best ${bestScore()}`;
    if (level > this.shownLevel) {
      this.levelUp.show(level);
    }
    this.shownLevel = level;
  }
}
