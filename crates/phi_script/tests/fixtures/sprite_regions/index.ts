import { Component, registerComponents } from 'phi-engine/scene';

class SpriteRegionChange extends Component {
  override onStart(): void {
    const sprite = this.sprite2d;
    if (!sprite) throw new Error('A sprite is required');
    sprite.region = { x: 2, y: 0, width: 2, height: 2 };
  }
}

registerComponents({ SpriteRegionChange });
