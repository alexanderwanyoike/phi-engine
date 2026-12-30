import type { Color } from '../math/Color';
import { checkShadowBias } from './checkShadowBias';
import { checkOptions } from '../runtime/checkOptions';
import { checkViewLayerSelection } from '../render/checkViewLayerSelection';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';

export type SpotLightOptions = Pick<
  SpotLight,
  'color' | 'intensity' | 'range' | 'innerAngle' | 'outerAngle'
> &
  Partial<
    Pick<SpotLight, 'shadows' | 'shadowDepthBias' | 'shadowNormalBias' | 'shadowCasterLayers'>
  >;

const OptionFields = Object.keys({
  color: true,
  intensity: true,
  range: true,
  innerAngle: true,
  outerAngle: true,
  shadows: true,
  shadowDepthBias: true,
  shadowNormalBias: true,
  shadowCasterLayers: true,
} satisfies Record<keyof SpotLightOptions, true>);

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

  private depthBias = 0.02;

  private normalBias = 1.8;

  private casterLayers: ViewLayerSelection = 'all';

  constructor(options: SpotLightOptions) {
    checkOptions(
      'SpotLight',
      options,
      OptionFields,
      '{ color: Color.White, intensity: 8, range: 10, innerAngle: 0.3, outerAngle: 0.6 }',
    );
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
    this.shadowDepthBias = options.shadowDepthBias ?? this.depthBias;
    this.shadowNormalBias = options.shadowNormalBias ?? this.normalBias;
    this.shadowCasterLayers = options.shadowCasterLayers ?? this.casterLayers;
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

  get shadowDepthBias(): number {
    return this.depthBias;
  }

  set shadowDepthBias(value: number) {
    checkShadowBias('SpotLight.shadowDepthBias', value, 0.02);
    this.depthBias = value;
  }

  get shadowNormalBias(): number {
    return this.normalBias;
  }

  set shadowNormalBias(value: number) {
    checkShadowBias('SpotLight.shadowNormalBias', value, 1.8);
    this.normalBias = value;
  }

  /** The view layers whose meshes cast a shadow from this light. `[]` casts no shadow. */
  get shadowCasterLayers(): ViewLayerSelection {
    return this.casterLayers;
  }

  set shadowCasterLayers(value: ViewLayerSelection) {
    this.casterLayers = checkViewLayerSelection('SpotLight.shadowCasterLayers', value);
  }
}
