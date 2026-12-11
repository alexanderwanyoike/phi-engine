import { cameraLayers } from './CameraValues';
import { checkRenderTextureName } from '../runtime/ViewNames';
import type { RenderTextureName } from './RenderTextureName';
import type { ViewLayerSelection } from './ViewLayerSelection';

export type TextureCameraOptions = Pick<TextureCameraState, 'target'> &
  Partial<Pick<TextureCameraState, 'order' | 'active' | 'layers'>>;

export class TextureCameraState {
  private targetValue: RenderTextureName;

  private orderValue = 0;

  private activeValue = true;

  private layerValue: ViewLayerSelection = 'all';

  constructor(
    private readonly kind: string,
    init: TextureCameraOptions,
  ) {
    checkRenderTextureName(`${kind}.target`, init.target);
    this.targetValue = init.target;
    this.order = init.order ?? 0;
    this.active = init.active ?? true;
    this.layers = init.layers ?? 'all';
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
    this.layerValue = cameraLayers(`${this.kind}.layers`, value);
  }
}
