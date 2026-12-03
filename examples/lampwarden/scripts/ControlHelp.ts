import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { Column, Layer, Text, Theme } from 'phi-engine/ui';
import { controlsFor } from './deviceControls';

/** Names the controls of the device that the player used last. */
export class ControlHelp extends Component {
  private help!: Text;

  override onStart(): void {
    this.help = new Text('');
    this.ui.add(
      new Layer({ anchor: 'top-right' }, [
        new Column({ padding: 16, background: Theme.panel }, [this.help]),
      ]),
    );
  }

  override onUpdate(): void {
    const { move, sprint, light, pause } = controlsFor(Input.lastDevice);
    this.help.text = [
      `Move: ${move}`,
      `Sprint: hold ${sprint}`,
      `Light a lamp: hold ${light}`,
      `Pause: ${pause}`,
    ].join('\n');
  }
}
