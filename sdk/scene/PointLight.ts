import { Color } from '../math/Color';
import {
  bindDataOwner,
  DATA_POINT,
  markDataDirty,
  rawColor,
  watchEntityData,
} from '../runtime/internal';

import { checkShadowBias } from './checkShadowBias';

interface DataOwner {
  [markDataDirty](mask: number): void;
  [watchEntityData](): void;
}

export class PointLight {
  declare private readonly engineDataBrand: void;

  #owner: DataOwner | null = null;

  #color: Color;

  #intensity: number;

  #radius: number;

  #shadows = false;

  private depthBias = 0.08;

  private normalBias = 0.6;

  constructor(color: Color = Color.White, intensity = 8.0, radius = 14.0) {
    this.#color = color.clone();
    this.#intensity = intensity;
    this.#radius = radius;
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
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }

  get intensity(): number {
    return this.#intensity;
  }

  set intensity(value: number) {
    if (value !== this.#intensity) {
      this.#intensity = value;
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }

  get radius(): number {
    return this.#radius;
  }

  set radius(value: number) {
    if (value !== this.#radius) {
      this.#radius = value;
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }

  get shadows(): boolean {
    return this.#shadows;
  }

  set shadows(value: boolean) {
    if (value !== this.#shadows) {
      this.#shadows = value;
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }

  get shadowDepthBias(): number {
    return this.depthBias;
  }

  set shadowDepthBias(value: number) {
    checkShadowBias('PointLight.shadowDepthBias', value, 0.08);
    if (value !== this.depthBias) {
      this.depthBias = value;
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }

  get shadowNormalBias(): number {
    return this.normalBias;
  }

  set shadowNormalBias(value: number) {
    checkShadowBias('PointLight.shadowNormalBias', value, 0.6);
    if (value !== this.normalBias) {
      this.normalBias = value;
      this.#owner?.[markDataDirty](DATA_POINT);
    }
  }
}
