import { Color } from '../math/Color';

export class PointLight {
  public color: Color;

  public intensity: number;

  public radius: number;

  public shadows = false;

  public shadowDepthBias = 0.08;

  public shadowNormalBias = 0.6;

  constructor(color: Color = Color.White, intensity = 8.0, radius = 14.0) {
    this.color = color.clone();
    this.intensity = intensity;
    this.radius = radius;
  }
}
