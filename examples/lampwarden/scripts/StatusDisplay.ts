import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Bar, Column, type ContainerOptions, Icon, Layer, Row, Text, Theme } from 'phi-engine/ui';
import { findComponent } from './findComponent';
import { Lamp } from './Lamp';
import { Lantern } from './Lantern';
import { Night } from './Night';

const LOW_OIL = new Color(0.85, 0.34, 0.24);
const LIT_LAMP = new Color(0.96, 0.8, 0.45);
const DARK_LAMP = new Color(0.42, 0.46, 0.47);
/** A row of a bar or icons with its label. */
const LINE: ContainerOptions = { align: 'center', gap: 12 };

/** Shows the oil, the lamps that burn and the night, and a message at the end of a night. */
export class StatusDisplay extends Component {
  public lowOil = 0.3;

  private lantern!: Lantern;

  private lamps: Lamp[] = [];

  private night!: Night;

  private oil!: Bar;

  private lampIcons: Icon[] = [];

  private burningLampsText!: Text;

  private nightText!: Text;

  private messageLayer!: Layer;

  private messageText!: Text;

  override onStart(): void {
    this.lantern = findComponent(this.scene, Lantern);
    this.lamps = this.scene.findAllWith(Lamp);
    this.night = findComponent(this.scene, Night);

    this.oil = new Bar();
    this.lampIcons = this.lamps.map(() => new Icon('circle', { color: DARK_LAMP }));
    this.burningLampsText = new Text('');
    this.nightText = new Text('', { size: 'heading' });
    this.ui.add(
      new Layer({ anchor: 'top-left' }, [
        new Column({ padding: 16, gap: 12, background: Theme.panel }, [
          this.nightText,
          new Row(LINE, [new Text('Oil'), this.oil]),
          new Row(LINE, [new Row({ gap: 6 }, this.lampIcons), this.burningLampsText]),
        ]),
      ]),
    );

    this.messageText = new Text('', { size: 'heading' });
    this.messageLayer = this.ui.add(
      new Layer({ anchor: 'center', visible: false }, [
        new Column({ padding: 24, background: Theme.panel }, [this.messageText]),
      ]),
    );
    this.show();
  }

  override onUpdate(): void {
    this.show();
  }

  private show(): void {
    const { level } = this.lantern;
    this.oil.value = level;
    this.oil.fill = level > this.lowOil ? Theme.barFill : LOW_OIL;

    this.lamps.forEach((lamp, index) => {
      this.lampIcons[index].color = lamp.isBurning ? LIT_LAMP : DARK_LAMP;
    });
    const burning = this.lamps.filter((lamp) => lamp.isBurning).length;
    this.burningLampsText.text = `${burning} of ${this.lamps.length} lamps`;
    this.nightText.text = `Night ${this.night.number} of ${this.night.nights}`;

    const message = this.currentMessage();
    this.messageText.text = message;
    this.messageLayer.visible = message !== '';
  }

  private currentMessage(): string {
    switch (this.night.phase) {
      case 'play':
        return '';
      case 'dawn':
        return 'Dawn';
      case 'lost':
        return 'The lantern went out. Press Space, or A on a gamepad, to try again';
      case 'won':
        return 'You kept the light. Press Space, or A on a gamepad, to play again';
    }
  }
}
