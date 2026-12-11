import { Component, Sprite2D, registerComponents } from 'phi-engine/scene';

class Screen extends Component {
  private updates = 0;

  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite || typeof sprite.image !== 'object' || sprite.image?.renderTexture !== 'view') {
      throw new Error('The render texture name did not reach the script.');
    }
    sprite.emissive = 0.75;
    try {
      sprite.region = { x: 0, y: 0, width: 1, height: 1 };
      throw new Error('A render texture accepted a region.');
    } catch (error) {
      if (!(error instanceof RangeError) || !error.message.includes('Sprite2D.region')) throw error;
    }
    this.scene.spawn({ name: 'AnotherScreen', sprite2d: { image: { renderTexture: 'second' } } });
  }

  override onUpdate(): void {
    this.updates += 1;
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required.');
    if (this.updates === 2) sprite.image = { renderTexture: 'second' };
    if (this.updates === 3) sprite.image = null;
    if (this.updates === 4) sprite.image = { renderTexture: 'view' };
  }
}

registerComponents({ Screen });
