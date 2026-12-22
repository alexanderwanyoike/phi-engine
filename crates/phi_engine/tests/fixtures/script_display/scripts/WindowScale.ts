import { Component } from 'phi-engine/scene';
import { Display } from 'phi-engine/settings';

const PICTURE = { width: 320, height: 180 };

function setWindowScale(scale: number): void {
  if (!Display.supports.sizes) return;
  Display.apply({ size: { width: PICTURE.width * scale, height: PICTURE.height * scale } });
}

/** The window of a pixel art game, which is a whole multiple of its picture. */
export class WindowScale extends Component {
  scale = 1;

  override onStart(): void {
    setWindowScale(this.scale);
  }
}
