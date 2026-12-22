import { Component, registerComponents } from 'phi-engine/scene';
import { Settings } from 'phi-engine/ui';

/** Reports the text scale that a script gets in its first step. */
class ReadTextScale extends Component {
  override onStart(): void {
    this.scene.spawn({ name: `text scale ${Settings.textScale}`, transform2d: {} });
  }
}

registerComponents({ ReadTextScale });
