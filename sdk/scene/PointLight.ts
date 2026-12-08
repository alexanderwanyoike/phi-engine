import { Color } from '../math/Color';

export class PointLight {
  declare private readonly engineDataBrand: void;

  public color: Color;

  public intensity: number;

  public radius: number;

  constructor(color: Color = Color.White, intensity = 8.0, radius = 14.0) {
    this.color = color.clone();
    this.intensity = intensity;
    this.radius = radius;
  }
}
