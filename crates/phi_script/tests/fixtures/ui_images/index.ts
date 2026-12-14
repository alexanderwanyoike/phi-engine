import { Time } from 'phi-engine/game';
import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';
import { Image, Layer } from 'phi-engine/ui';

class InterfaceImages extends Component {
  private panel!: Image;

  override onStart(): void {
    this.panel = new Image({ renderTexture: 'map' }, { width: 80, height: 40 });
    this.ui.add(new Layer({}, [this.panel]));
  }

  override onUpdate(): void {
    if (Time.frame === 2) {
      this.panel.source = 'assets/panel.png';
      this.panel.source = { renderTexture: 'map' };
      this.panel.width = 80;
    }
    if (Time.frame === 3) {
      this.panel.source = 'assets/panel.png';
      this.panel.tint = new Color(0.5, 1, 1);
    }
    if (Time.frame === 4) {
      this.panel.source = { renderTexture: 'map' };
    }
    if (Time.frame === 5) {
      this.panel.source = { renderTexture: 'map' };
    }
  }
}

registerComponents({ InterfaceImages });
