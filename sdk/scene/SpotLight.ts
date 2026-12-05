import type { Color } from '../math/Color';

export interface SpotLightOptions {
  color: Color;
  intensity: number;
  range: number;
  innerAngle: number;
  outerAngle: number;
  shadows?: boolean;
}

/** A light pointing along its local negative Z axis. The engine limits the cone half-angles when it receives them. The script retains its own values. */
export class SpotLight {
  public color: Color;

  public intensity: number;

  public range: number;

  public innerAngle: number;

  public outerAngle: number;

  public shadows: boolean;

  constructor(options: SpotLightOptions) {
    this.color = options.color.clone();
    this.intensity = options.intensity;
    this.range = options.range;
    this.innerAngle = options.innerAngle;
    this.outerAngle = options.outerAngle;
    this.shadows = options.shadows ?? false;
  }
}
