import { Color } from '../math/Color';

export class PointLight {
  public color: Color;

  public intensity: number;

  public radius: number;

  constructor(color: Color = Color.WHITE, intensity = 8.0, radius = 14.0) {
    this.color = color.clone();
    this.intensity = intensity;
    this.radius = radius;
  }
}
