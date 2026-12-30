import { Component, Sprite2D, registerComponents } from 'phi-engine/scene';

class ShapeHalfSizeProbe extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required');
    if (sprite.shapeHalfSize !== 0.5) {
      throw new Error(`The scene half size did not reach the script: ${sprite.shapeHalfSize}`);
    }
    if (new Sprite2D().shapeHalfSize !== 1) throw new Error('The default half size is not 1');
    for (const value of [0, -1, Number.NaN, Number.POSITIVE_INFINITY]) {
      try {
        sprite.shapeHalfSize = value;
      } catch (error) {
        if (error instanceof RangeError && error.message.includes('Sprite2D.shapeHalfSize')) {
          continue;
        }
        throw error;
      }
      throw new Error(`The half size ${value} was accepted`);
    }
    try {
      new Sprite2D({ shapeHalfSize: 0 });
      throw new Error('The option shapeHalfSize 0 was accepted');
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
    }
    sprite.shapeHalfSize = 2;
    this.scene.spawn({ name: 'NewShape', sprite2d: { shape: 'circle', shapeHalfSize: 0.25 } });
  }
}

registerComponents({ ShapeHalfSizeProbe });
