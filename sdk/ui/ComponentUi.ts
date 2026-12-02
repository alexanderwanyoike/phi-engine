import type { Element } from './Element';
import type { Layer } from './Layer';
import type { UiBridge } from '../runtime/UiBridge';
import type { Viewport } from './Viewport';

/**
 * The interface elements of one component, as `this.ui`. The component owns the layers that
 * it adds here, and Phi removes them when the component is destroyed.
 */
export class ComponentUi {
  /** @internal */
  readonly id: number;

  private readonly layers: Layer[] = [];

  private readonly bridge: UiBridge;

  /** @internal */
  constructor(bridge: UiBridge) {
    this.bridge = bridge;
    this.id = bridge.newOwnerId();
  }

  /** The window of the game in UI units, as it was at the start of this step. */
  get viewport(): Viewport {
    return this.bridge.viewport;
  }

  /** Shows a layer and its elements on the screen, and returns the layer. */
  add<T extends Layer>(layer: T): T {
    if (layer.owner !== null) {
      throw new Error(`Layer ${layer.id} is already on the screen.`);
    }
    layer.setOwner(this);
    this.layers.push(layer);
    this.bridge.added(layer);
    return layer;
  }

  /** Removes a layer and its elements from the screen. */
  remove(layer: Layer): void {
    const index = this.layers.indexOf(layer);
    if (index < 0) {
      throw new Error(`Layer ${layer.id} is not a layer of this component.`);
    }
    this.layers.splice(index, 1);
    this.bridge.removed(layer);
    layer.setOwner(null);
  }

  /** @internal */
  removeAll(): void {
    [...this.layers].forEach((layer) => this.remove(layer));
  }

  /** @internal */
  added(element: Element): void {
    this.bridge.added(element);
  }

  /** @internal */
  changed(element: Element): void {
    this.bridge.changed(element);
  }

  /** @internal */
  removed(element: Element): void {
    this.bridge.removed(element);
  }
}
