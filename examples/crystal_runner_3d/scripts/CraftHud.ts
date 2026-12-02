import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Bar, Column, Layer, Row, Text, Theme } from 'phi-engine/ui';
import { HoverCraftController } from './HoverCraftController';

// Interface colours are sRGB, as in CSS.
const HEALTHY = new Color(0.18, 0.88, 0.65);
const LOW_HULL = new Color(1.0, 0.33, 0.38);
const BOOST = new Color(0.3, 0.86, 1.0);

/** Shows the hull, the boost, the level and the score of the craft on its entity. */
export class CraftHud extends Component {
  private craft!: HoverCraftController;

  private hull!: Bar;

  private hullText!: Text;

  private boost!: Bar;

  private level!: Text;

  private score!: Text;

  override onStart(): void {
    const craft = this.getComponent(HoverCraftController);
    if (!craft) {
      throw new Error('CraftHud needs a HoverCraftController on its entity');
    }
    this.craft = craft;

    this.hull = new Bar({ width: 200 });
    this.hullText = new Text('');
    this.boost = new Bar({ width: 200, fill: BOOST });
    this.level = new Text('');
    this.score = new Text('', { size: 'heading' });
    this.ui.add(
      new Layer({ anchor: 'top-left' }, [
        new Column({ padding: 16, gap: 10, background: Theme.panel }, [
          this.score,
          this.level,
          new Row({ align: 'center', gap: 12 }, [this.hull, this.hullText]),
          new Row({ align: 'center', gap: 12 }, [this.boost, new Text('Boost')]),
        ]),
      ]),
    );
    this.show();
  }

  override onUpdate(): void {
    this.show();
  }

  private show(): void {
    const { hp, maxHp, level, score } = this.craft;
    const hull = hp / Math.max(1, maxHp);
    this.hull.value = hull;
    this.hull.fill = hull > 0.35 ? HEALTHY : LOW_HULL;
    this.hullText.text = `Hull ${hp}/${maxHp}`;
    this.boost.value = this.craft.boostCharge;
    this.level.text = `Level ${level}`;
    this.score.text = `Score ${score}`;
  }
}
