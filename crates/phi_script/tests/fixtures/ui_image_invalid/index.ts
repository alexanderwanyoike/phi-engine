import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';
import type { TextureLink } from 'phi-engine/render';
import { Image } from 'phi-engine/ui';

class BrokenImageSource extends Component {
  override onStart(): void {
    new Image('assets/panel.wav' as TextureLink, { width: 80, height: 40 });
  }
}

class BrokenImageSize extends Component {
  override onStart(): void {
    new Image({ renderTexture: 'map' }, { width: 0, height: 40 });
  }
}

class BrokenImageTint extends Component {
  override onStart(): void {
    new Image({ renderTexture: 'map' }, { width: 80, height: 40, tint: new Color(1e40, 1, 1) });
  }
}

class BrokenImageTintUpdate extends Component {
  override onStart(): void {
    const image = new Image({ renderTexture: 'map' }, { width: 80, height: 40 });
    image.tint = new Color(1, Number.NaN, 1);
  }
}

registerComponents({ BrokenImageSource, BrokenImageSize, BrokenImageTint, BrokenImageTintUpdate });
