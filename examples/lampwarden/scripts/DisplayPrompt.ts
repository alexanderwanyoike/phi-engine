import { Display, Settings } from 'phi-engine/settings';
import { type Anchor, Button, type Layer, Text } from 'phi-engine/ui';
import { menuLayer } from './menuLayer';

/** Asks the player to keep a change of the window. With no answer, the old window comes back. */
export class DisplayPrompt {
  readonly layer: Layer;

  private readonly secondsLeft = new Text('');

  constructor(anchor: Anchor) {
    this.layer = menuLayer(
      [
        new Text('Keep these settings?'),
        this.secondsLeft,
        new Button('Keep', () => {
          Display.confirm();
          Settings.save();
        }),
        new Button('Revert', () => Display.revert()),
      ],
      { anchor, order: 3, visible: false },
    );
  }

  get isOpen(): boolean {
    return this.layer.visible;
  }

  update(): void {
    const { change } = Display;
    this.layer.visible = change.state === 'waiting';
    if (change.state !== 'waiting') return;
    this.secondsLeft.text = `Revert in ${Math.ceil(change.secondsLeft)} s`;
  }

  hide(): void {
    this.layer.visible = false;
  }
}
