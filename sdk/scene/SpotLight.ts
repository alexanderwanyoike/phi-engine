import type { Color } from '../math/Color';

export interface SpotLightOptions {
  color: Color;
  intensity: number;
  range: number;
  innerAngle: number;
  outerAngle: number;
  shadows?: boolean;
}

function checkAngle(call: string, value: number, min: number, max: number): void {
  if (!Number.isFinite(value) || value < min || value > max) {
    const upper = max === Math.PI / 2 ? 'pi/2' : max;
    throw new RangeError(
      `${call} needs an angle from ${min} to ${upper} radians, such as ${min}. It got ${value}.`,
    );
  }
}

/** A light pointing along its local negative Z axis. The cone half-angles are finite radians with 0 <= innerAngle <= outerAngle <= pi/2. A wrong angle throws a RangeError. */
export class SpotLight {
  declare private readonly engineDataBrand: void;

  public color: Color;

  public intensity: number;

  public range: number;

  private inner: number;

  private outer: number;

  public shadows: boolean;

  constructor(options: SpotLightOptions) {
    this.color = options.color.clone();
    this.intensity = options.intensity;
    this.range = options.range;
    checkAngle('SpotLight constructor innerAngle', options.innerAngle, 0, Math.PI / 2);
    checkAngle('SpotLight constructor outerAngle', options.outerAngle, 0, Math.PI / 2);
    if (options.innerAngle > options.outerAngle) {
      throw new RangeError(
        `SpotLight constructor needs innerAngle at or below outerAngle, such as 0.3 and 0.6. It got ${options.innerAngle} and ${options.outerAngle}.`,
      );
    }
    this.inner = options.innerAngle;
    this.outer = options.outerAngle;
    this.shadows = options.shadows ?? false;
  }

  get innerAngle(): number {
    return this.inner;
  }

  set innerAngle(value: number) {
    checkAngle('SpotLight.innerAngle', value, 0, this.outer);
    this.inner = value;
  }

  get outerAngle(): number {
    return this.outer;
  }

  set outerAngle(value: number) {
    checkAngle('SpotLight.outerAngle', value, this.inner, Math.PI / 2);
    this.outer = value;
  }
}
