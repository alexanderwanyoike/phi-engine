import { Color } from '../math/Color';
import { cameraColor, positiveCameraNumber } from './CameraValues';
import type { RenderTextureName } from './RenderTextureName';
import { TextureCameraState } from './TextureCameraState';
import type { TextureCameraOptions } from './TextureCameraOptions';
import type { ViewLayerSelection } from './ViewLayerSelection';

export type TextureCamera2DOptions = TextureCameraOptions &
  Partial<Pick<TextureCamera2D, 'halfHeight' | 'clearColor'>>;

/** Draws a 2D view from the entity's world position into a render texture. */
export class TextureCamera2D {
  declare private readonly engineDataBrand: void;

  private readonly state: TextureCameraState;

  private height: number;

  private clear: Color;

  constructor(init: TextureCamera2DOptions) {
    this.state = new TextureCameraState('TextureCamera2D', init);
    this.height = positiveCameraNumber(
      'TextureCamera2D.halfHeight',
      init.halfHeight === undefined ? 12 : init.halfHeight,
      12,
    );
    this.clear = cameraColor(
      'TextureCamera2D.clearColor',
      init.clearColor === undefined ? new Color(0.025, 0.028, 0.055) : init.clearColor,
    );
  }

  get target(): RenderTextureName {
    return this.state.target;
  }

  set target(value: RenderTextureName) {
    this.state.target = value;
  }

  get order(): number {
    return this.state.order;
  }

  set order(value: number) {
    this.state.order = value;
  }

  get active(): boolean {
    return this.state.active;
  }

  set active(value: boolean) {
    this.state.active = value;
  }

  get layers(): ViewLayerSelection {
    return this.state.layers;
  }

  set layers(value: ViewLayerSelection) {
    this.state.layers = value;
  }

  get halfHeight(): number {
    return this.height;
  }

  set halfHeight(value: number) {
    this.height = positiveCameraNumber('TextureCamera2D.halfHeight', value, 12);
  }

  get clearColor(): Color {
    return this.clear.clone();
  }

  set clearColor(value: Color) {
    this.clear = cameraColor('TextureCamera2D.clearColor', value);
  }
}
