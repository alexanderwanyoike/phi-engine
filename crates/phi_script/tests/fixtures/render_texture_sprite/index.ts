import { Component, Sprite2D, registerComponents } from 'phi-engine/scene';

class Screen extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite || sprite.image !== null) {
      throw new Error('The render texture is not a file image.');
    }
    sprite.emissive = 0.75;
  }
}

registerComponents({ Screen });
