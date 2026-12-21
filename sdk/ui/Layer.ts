import { Container } from './Container';
import { finiteNumber } from './finiteNumber';
import { wholeNumber } from './wholeNumber';
import type { Anchor } from './Anchor';
import type { Element } from './Element';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface LayerOptions {
  /** The point of the screen where the layer stays. The default is `top-left`. */
  anchor?: Anchor;
  /** A move from the anchor in UI units. Layers also stay 32 UI units from the screen edges. */
  offset?: [number, number];
  /** Layers with a higher order draw over layers with a lower order. The default is 0. */
  order?: number;
  /**
   * A visible modal layer keeps the focus, and hides the game actions from the scripts until
   * the player releases them. The default is false.
   */
  modal?: boolean;
  /** The default is true. */
  visible?: boolean;
  /**
   * The layer draws into the scene before bloom, so its bright pixels glow. It draws under all
   * layers without bloom. Basic draws it as a normal layer. The default is false.
   */
  bloom?: boolean;
}

const OptionFields = Object.keys({
  anchor: true,
  offset: true,
  order: true,
  modal: true,
  visible: true,
  bloom: true,
} satisfies Record<keyof LayerOptions, true>);

/** The root of a tree of elements. Add it to the screen with `this.ui.add()` in a component. */
export class Layer extends Container {
  private anchorValue: Anchor;

  private offsetValue: [number, number];

  private orderValue: number;

  private modalValue: boolean;

  private visibleValue: boolean;

  private bloomValue: boolean;

  constructor(options: LayerOptions = {}, children: readonly Element[] = []) {
    checkOptions('Layer', options, OptionFields, "{ anchor: 'center' }");
    super('layer', children);
    this.anchorValue = options.anchor ?? 'top-left';
    this.offsetValue = Layer.finiteOffset(options.offset ?? [0, 0]);
    this.orderValue = wholeNumber('Layer.order', options.order ?? 0);
    this.modalValue = options.modal ?? false;
    this.visibleValue = options.visible ?? true;
    this.bloomValue = options.bloom ?? false;
  }

  get anchor(): Anchor {
    return this.anchorValue;
  }

  set anchor(value: Anchor) {
    this.anchorValue = value;
    this.changed();
  }

  /** A copy of the offset. Set a new offset to change it. */
  get offset(): [number, number] {
    return [...this.offsetValue];
  }

  set offset(value: [number, number]) {
    this.offsetValue = Layer.finiteOffset(value);
    this.changed();
  }

  get order(): number {
    return this.orderValue;
  }

  set order(value: number) {
    this.orderValue = wholeNumber('Layer.order', value);
    this.changed();
  }

  get modal(): boolean {
    return this.modalValue;
  }

  set modal(value: boolean) {
    this.modalValue = value;
    this.changed();
  }

  get visible(): boolean {
    return this.visibleValue;
  }

  set visible(value: boolean) {
    this.visibleValue = value;
    this.changed();
  }

  get bloom(): boolean {
    return this.bloomValue;
  }

  set bloom(value: boolean) {
    this.bloomValue = value;
    this.changed();
  }

  private static finiteOffset([x, y]: [number, number]): [number, number] {
    return [finiteNumber('Layer.offset x', x), finiteNumber('Layer.offset y', y)];
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      anchor: this.anchorValue,
      offset: this.offsetValue,
      order: this.orderValue,
      modal: this.modalValue,
      visible: this.visibleValue,
      bloom: this.bloomValue,
    };
  }
}
