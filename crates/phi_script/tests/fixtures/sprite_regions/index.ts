import { Component, Sprite2D, registerComponents } from 'phi-engine/scene';

class SpriteRegionChange extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required');
    sprite.region = { x: 2, y: 0, width: 2, height: 2 };
  }
}

const path = 'assets/images/sheet.png';
const other = 'assets/images/other.png';
const free = 'assets/images/free.png';

class SpriteWireProbe extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required');
    if (sprite.image !== path || sprite.filter !== 'pixelated' ||
        sprite.region?.x !== 0 || sprite.region.width !== 2 || sprite.region.height !== 2) {
      throw new Error('The scene sprite fields were not sent to the script');
    }
    sprite.region = null;
    sprite.image = other;
    sprite.filter = 'smooth';
    this.scene.spawn({
      name: 'NewSprite',
      sprite2d: { image: path, region: { x: 2, y: 0, width: 2, height: 2 }, filter: 'pixelated' },
    });
  }
}

class SpriteRangeProbe extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required');
    const expectRangeError = (call: () => void) => {
      try {
        call();
      } catch (error) {
        if (error instanceof RangeError && error.message.includes('Sprite2D.region')) return;
        throw error;
      }
      throw new Error('Expected a range error');
    };
    for (const region of [
      { x: 0, y: 0, width: 0, height: 2 },
      { x: 0, y: 0, width: 2, height: 0 },
      { x: -1, y: 0, width: 2, height: 2 },
      { x: 3, y: 0, width: 2, height: 2 },
      { x: 0, y: 1, width: 2, height: 2 },
      { x: 0.5, y: 0, width: 2, height: 2 },
      { x: 0xffffffff, y: 0, width: 2, height: 2 },
    ]) {
      expectRangeError(() => { sprite.region = region; });
    }
    expectRangeError(() => { sprite.image = null; });
    try {
      sprite.image = 'assets/sounds/step.wav' as typeof path;
      throw new Error('A wrong image path was accepted');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('assets/sounds/step.wav')) throw error;
    }
    const selectedFrame = { x: 2, y: 0, width: 2, height: 2, frame: 1 };
    sprite.region = selectedFrame;
  }
}

class SpriteFreeLoad extends Component {
  private updates = 0;

  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite) throw new Error('A sprite is required');
    try {
      new Sprite2D({ image: free, region: { x: 0, y: 0, width: 1, height: 1 } });
      throw new Error('The constructor accepted a region without image dimensions');
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
    }
    sprite.region = null;
    sprite.image = free;
    try {
      sprite.region = { x: 0, y: 0, width: 1, height: 1 };
      throw new Error('A region was accepted before its image loaded');
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
    }
  }

  override onUpdate(): void {
    this.updates += 1;
    const sprite = this.get(Sprite2D);
    if (sprite && this.updates === 2) {
      sprite.region = { x: 2, y: 0, width: 2, height: 2 };
    }
  }
}

class FailedImageSnapshot extends Component {
  override onStart(): void {
    const sprite = this.get(Sprite2D);
    if (!sprite || sprite.image !== 'assets/images/missing.png' || sprite.region?.width !== 2) {
      throw new Error('The failed image lost its scene region');
    }
    sprite.emissive = 0.5;
  }
}

registerComponents({ SpriteRegionChange, SpriteWireProbe, SpriteRangeProbe, SpriteFreeLoad, FailedImageSnapshot });
