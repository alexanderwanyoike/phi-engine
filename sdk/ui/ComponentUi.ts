import type { Element } from './Element';
import type { Layer } from './Layer';
import type { UiTracker } from '../runtime/UiTracker';

/**
 * The interface elements of one component, as `this.ui`. The component owns the layers that
 * it adds here, and Phi removes them when the component is destroyed.
 */
export class ComponentUi {
  /** @internal */
  readonly id: number;

  private readonly layers: Layer[] = [];

  private readonly tracker: UiTracker;

  /** @internal */
  constructor(tracker: UiTracker) {
    this.tracker = tracker;
    this.id = tracker.newOwnerId();
  }

  /** Shows a layer and its elements on the screen, and returns the layer. */
  add<T extends Layer>(layer: T): T {
    if (layer.owner !== null) {
      throw new Error(`Layer ${layer.id} is already on the screen.`);
    }
    layer.setOwner(this);
    this.layers.push(layer);
    this.tracker.added(layer);
    return layer;
  }

  /** Removes a layer and its elements from the screen. */
  remove(layer: Layer): void {
    const index = this.layers.indexOf(layer);
    if (index < 0) {
      throw new Error(`Layer ${layer.id} is not a layer of this component.`);
    }
    this.layers.splice(index, 1);
    this.tracker.removed(layer);
    layer.setOwner(null);
  }

  /** @internal */
  removeAll(): void {
    [...this.layers].forEach((layer) => this.remove(layer));
  }

  /** @internal */
  added(element: Element): void {
    this.tracker.added(element);
  }

  /** @internal */
  changed(element: Element): void {
    this.tracker.changed(element);
  }

  /** @internal */
  removed(element: Element): void {
    this.tracker.removed(element);
  }
}
