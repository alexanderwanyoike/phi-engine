import { Color } from '../math/Color';
import type { CameraClear } from './CameraClear';
import { cameraClear, positiveCameraNumber } from './CameraValues';
import type { RenderTextureName } from './RenderTextureName';
import { TextureCameraState } from './TextureCameraState';
import type { TextureCamera2DOptions } from './TextureCamera2DOptions';
import type { ViewLayerSelection } from './ViewLayerSelection';
import { checkOptions } from '../runtime/checkOptions';

const OptionFields = Object.keys({
  target: true,
  order: true,
  active: true,
  layers: true,
  halfHeight: true,
  clear: true,
} satisfies Record<keyof TextureCamera2DOptions, true>);

/** Draws a 2D view from the entity's world position into a render texture. */
export class TextureCamera2D {
  declare private readonly engineDataBrand: void;

  private readonly state: TextureCameraState;

  private height: number;

  private clearValue: CameraClear;

  constructor(init: TextureCamera2DOptions) {
    checkOptions('TextureCamera2D', init, OptionFields, "{ target: 'minimap' }");
    this.state = new TextureCameraState('TextureCamera2D', init);
    this.height = positiveCameraNumber(
      'TextureCamera2D.halfHeight',
      init.halfHeight === undefined ? 12 : init.halfHeight,
      12,
    );
    this.clearValue = cameraClear(
      'TextureCamera2D.clear',
      init.clear === undefined ? new Color(0.025, 0.028, 0.055) : init.clear,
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

  get clear(): CameraClear {
    return this.clearValue;
  }

  set clear(value: CameraClear) {
    this.clearValue = cameraClear('TextureCamera2D.clear', value);
  }
}
