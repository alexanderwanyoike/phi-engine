import { checkViewLayerSelection } from './checkViewLayerSelection';
import { checkRenderTextureName } from '../runtime/ViewNames';
import type { RenderTextureName } from './RenderTextureName';
import type { ViewLayerSelection } from './ViewLayerSelection';

import type { TextureCameraOptions } from './TextureCameraOptions';

export class TextureCameraState {
  private targetValue: RenderTextureName;

  private orderValue = 0;

  private activeValue = true;

  private layerValue: ViewLayerSelection = 'all';

  constructor(
    private readonly kind: string,
    init: TextureCameraOptions,
  ) {
    if (init === null || typeof init !== 'object' || Array.isArray(init)) {
      throw new Error(
        `${kind} needs options, such as { target: 'map' }. It got ${JSON.stringify(init)}.`,
      );
    }
    checkRenderTextureName(`${kind}.target`, init.target);
    this.targetValue = init.target;
    this.order = init.order === undefined ? 0 : init.order;
    this.active = init.active === undefined ? true : init.active;
    this.layers = init.layers === undefined ? 'all' : init.layers;
  }

  get target(): RenderTextureName {
    return this.targetValue;
  }

  set target(value: RenderTextureName) {
    checkRenderTextureName(`${this.kind}.target`, value);
    this.targetValue = value;
  }

  get order(): number {
    return this.orderValue;
  }

  set order(value: number) {
    if (!Number.isInteger(value) || value < -0x80000000 || value > 0x7fffffff) {
      throw new RangeError(
        `${this.kind}.order needs a 32-bit integer, such as 0. It got ${value}.`,
      );
    }
    this.orderValue = value;
  }

  get active(): boolean {
    return this.activeValue;
  }

  set active(value: boolean) {
    if (typeof value !== 'boolean') {
      throw new Error(
        `${this.kind}.active needs a boolean, such as true. It got ${String(value)}.`,
      );
    }
    this.activeValue = value;
  }

  get layers(): ViewLayerSelection {
    return this.layerValue;
  }

  set layers(value: ViewLayerSelection) {
    this.layerValue = checkViewLayerSelection(`${this.kind}.layers`, value);
  }
}
