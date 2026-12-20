import { Component, registerComponents } from 'phi-engine/scene';
import { Layer, Text } from 'phi-engine/ui';

/** The night number of a HUD in the display font of the project. */
class NightNumber extends Component {
  override onStart(): void {
    this.ui.add(new Layer({}, [new Text('Night 1', { font: 'fonts/Exo2-Regular.ttf' })]));
  }
}

registerComponents({ NightNumber });
