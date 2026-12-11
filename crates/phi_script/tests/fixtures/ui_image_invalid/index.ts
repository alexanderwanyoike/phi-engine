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

registerComponents({ BrokenImageSource, BrokenImageSize });
