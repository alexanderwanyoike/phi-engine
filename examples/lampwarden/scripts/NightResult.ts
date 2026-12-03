import { Component, Scene } from 'phi-engine/scene';
import { Button, type Layer, Text } from 'phi-engine/ui';
import { findComponent } from './findComponent';
import { menuLayer } from './menuLayer';
import { Night } from './Night';
import { TITLE_SCENE } from './scenePaths';

/** Shows the result at the end of a night, and lets the player choose what comes next. */
export class NightResult extends Component {
  private night!: Night;

  private layer!: Layer;

  private heading!: Text;

  private detail!: Text;

  private next!: Button;

  override onStart(): void {
    this.night = findComponent(this.scene, Night);
    this.heading = new Text('', { size: 'heading' });
    this.detail = new Text('');
    this.next = new Button('', () => this.startNext());
    this.layer = this.ui.add(
      menuLayer(
        [
          this.heading,
          this.detail,
          this.next,
          new Button('Title', () => Scene.change(TITLE_SCENE)),
        ],
        { visible: false },
      ),
    );
  }

  override onUpdate(): void {
    const { phase, number } = this.night;
    this.layer.visible = phase !== 'play';
    switch (phase) {
      case 'play':
        break;
      case 'dawn':
        this.show(
          'Dawn',
          `All five lamps burned until dawn. Night ${number + 1} is harder.`,
          'Next night',
        );
        break;
      case 'lost':
        this.show('The lantern went out', `You can play night ${number} again.`, 'Play again');
        break;
      case 'won':
        this.show('You kept the light', 'The lamps burned through all three nights.', 'Play again');
        break;
    }
  }

  private show(heading: string, detail: string, next: string): void {
    this.heading.text = heading;
    this.detail.text = detail;
    this.next.label = next;
  }

  private startNext(): void {
    const { phase, number } = this.night;
    switch (phase) {
      case 'play':
        break;
      case 'dawn':
        this.night.start(number + 1);
        break;
      case 'lost':
        this.night.start(number);
        break;
      case 'won':
        this.night.start(1);
        break;
    }
  }
}
