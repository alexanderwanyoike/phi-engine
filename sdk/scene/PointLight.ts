import { Color } from '../math/Color';

import { checkShadowBias } from './checkShadowBias';

export class PointLight {
  declare private readonly engineDataBrand: void;

  public color: Color;

  public intensity: number;

  public radius: number;

  public shadows = false;

  private depthBias = 0.08;

  private normalBias = 0.6;

  constructor(color: Color = Color.White, intensity = 8.0, radius = 14.0) {
    this.color = color.clone();
    this.intensity = intensity;
    this.radius = radius;
  }

  get shadowDepthBias(): number {
    return this.depthBias;
  }

  set shadowDepthBias(value: number) {
    checkShadowBias('PointLight.shadowDepthBias', value, 0.08);
    this.depthBias = value;
  }

  get shadowNormalBias(): number {
    return this.normalBias;
  }

  set shadowNormalBias(value: number) {
    checkShadowBias('PointLight.shadowNormalBias', value, 0.6);
    this.normalBias = value;
  }
}
