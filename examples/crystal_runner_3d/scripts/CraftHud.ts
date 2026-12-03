import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Bar, Column, type ContainerOptions, Layer, Row, Text, Theme } from 'phi-engine/ui';
import { HoverCraftController } from './HoverCraftController';

const HEALTHY = new Color(0.18, 0.88, 0.65);
const LOW_HULL = new Color(1.0, 0.33, 0.38);
const BOOST = new Color(0.3, 0.86, 1.0);
/** The bar shows the low hull colour at this share of the hull or less. */
const LOW_HULL_SHARE = 0.35;
/** A row of a bar or icons with its label. */
const LINE: ContainerOptions = { align: 'center', gap: 12 };

/** Shows the hull, the boost, the level and the score of the craft on its entity. */
export class CraftHud extends Component {
  private craft!: HoverCraftController;

  private hull!: Bar;

  private hullText!: Text;

  private boost!: Bar;

  private levelText!: Text;

  private scoreText!: Text;

  override onStart(): void {
    const craft = this.getComponent(HoverCraftController);
    if (!craft) {
      throw new Error('CraftHud needs a HoverCraftController on its entity');
    }
    this.craft = craft;

    this.hull = new Bar({ width: 200 });
    this.hullText = new Text('');
    this.boost = new Bar({ width: 200, fill: BOOST });
    this.levelText = new Text('');
    this.scoreText = new Text('', { size: 'heading' });
    this.ui.add(
      new Layer({ anchor: 'top-left' }, [
        new Column({ padding: 16, gap: 10, background: Theme.panel }, [
          this.scoreText,
          this.levelText,
          new Row(LINE, [this.hull, this.hullText]),
          new Row(LINE, [this.boost, new Text('Boost')]),
        ]),
      ]),
    );
    this.show();
  }

  override onUpdate(): void {
    this.show();
  }

  private show(): void {
    const { hp, maxHp, level, score, boostCharge } = this.craft;
    const hull = hp / Math.max(1, maxHp);
    this.hull.value = hull;
    this.hull.fill = hull > LOW_HULL_SHARE ? HEALTHY : LOW_HULL;
    this.hullText.text = `Hull ${hp}/${maxHp}`;
    this.boost.value = boostCharge;
    this.levelText.text = `Level ${level}`;
    this.scoreText.text = `Score ${score}`;
  }
}
