import type { Color } from '../math/Color';
import {
  bindDataOwner,
  DATA_SPOT,
  markDataDirty,
  rawColor,
  watchEntityData,
} from '../runtime/internal';
import { checkShadowBias } from './checkShadowBias';

interface DataOwner {
  [markDataDirty](mask: number): void;
  [watchEntityData](): void;
}

export type SpotLightOptions = Pick<
  SpotLight,
  'color' | 'intensity' | 'range' | 'innerAngle' | 'outerAngle'
> &
  Partial<Pick<SpotLight, 'shadows' | 'shadowDepthBias' | 'shadowNormalBias'>>;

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

  #owner: DataOwner | null = null;

  #color: Color;

  #intensity: number;

  #range: number;

  private inner: number;

  private outer: number;

  #shadows: boolean;

  private depthBias = 0.02;

  private normalBias = 1.8;

  constructor(options: SpotLightOptions) {
    this.#color = options.color.clone();
    this.#intensity = options.intensity;
    this.#range = options.range;
    checkAngle('SpotLight constructor innerAngle', options.innerAngle, 0, Math.PI / 2);
    checkAngle('SpotLight constructor outerAngle', options.outerAngle, 0, Math.PI / 2);
    if (options.innerAngle > options.outerAngle) {
      throw new RangeError(
        `SpotLight constructor needs innerAngle at or below outerAngle, such as 0.3 and 0.6. It got ${options.innerAngle} and ${options.outerAngle}.`,
      );
    }
    this.inner = options.innerAngle;
    this.outer = options.outerAngle;
    this.#shadows = options.shadows ?? false;
    this.shadowDepthBias = options.shadowDepthBias ?? this.depthBias;
    this.shadowNormalBias = options.shadowNormalBias ?? this.normalBias;
  }

  [bindDataOwner](owner: DataOwner | null): void {
    this.#owner = owner;
  }

  get [rawColor](): Color {
    return this.#color;
  }

  get color(): Color {
    this.#owner?.[watchEntityData]();
    return this.#color;
  }

  set color(value: Color) {
    const prev = this.#color;
    this.#color = value;
    if (
      !value ||
      !prev ||
      value.r !== prev.r ||
      value.g !== prev.g ||
      value.b !== prev.b ||
      value.a !== prev.a
    ) {
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get intensity(): number {
    return this.#intensity;
  }

  set intensity(value: number) {
    if (value !== this.#intensity) {
      this.#intensity = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get range(): number {
    return this.#range;
  }

  set range(value: number) {
    if (value !== this.#range) {
      this.#range = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get shadows(): boolean {
    return this.#shadows;
  }

  set shadows(value: boolean) {
    if (value !== this.#shadows) {
      this.#shadows = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get innerAngle(): number {
    return this.inner;
  }

  set innerAngle(value: number) {
    checkAngle('SpotLight.innerAngle', value, 0, this.outer);
    if (value !== this.inner) {
      this.inner = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get outerAngle(): number {
    return this.outer;
  }

  set outerAngle(value: number) {
    checkAngle('SpotLight.outerAngle', value, this.inner, Math.PI / 2);
    if (value !== this.outer) {
      this.outer = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get shadowDepthBias(): number {
    return this.depthBias;
  }

  set shadowDepthBias(value: number) {
    checkShadowBias('SpotLight.shadowDepthBias', value, 0.02);
    if (value !== this.depthBias) {
      this.depthBias = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }

  get shadowNormalBias(): number {
    return this.normalBias;
  }

  set shadowNormalBias(value: number) {
    checkShadowBias('SpotLight.shadowNormalBias', value, 1.8);
    if (value !== this.normalBias) {
      this.normalBias = value;
      this.#owner?.[markDataDirty](DATA_SPOT);
    }
  }
}
