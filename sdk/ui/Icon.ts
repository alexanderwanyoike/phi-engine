import { Element } from './Element';
import { finiteColor } from './finiteColor';
import { finiteNumber } from './finiteNumber';
import { Theme } from './Theme';
import type { Color } from '../math/Color';
import type { IconShape } from './IconShape';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface IconOptions {
  /** The width and the height in UI units. The default is `Theme.iconSize`. */
  size?: number;
  /** The default is `Theme.text`. */
  color?: Color;
}

const OptionFields = Object.keys({
  size: true,
  color: true,
} satisfies Record<keyof IconOptions, true>);

/** A simple shape, such as a lamp in a row of lamps. */
export class Icon extends Element {
  private shapeValue: IconShape;

  private sizeValue: number;

  private colorValue: Color;

  constructor(shape: IconShape, options: IconOptions = {}) {
    super('icon');
    checkOptions('Icon', options, OptionFields, '{ size: 24 }');
    this.shapeValue = shape;
    this.sizeValue = finiteNumber('Icon.size', options.size ?? Theme.iconSize);
    this.colorValue = finiteColor('Icon.color', options.color ?? Theme.text);
  }

  get shape(): IconShape {
    return this.shapeValue;
  }

  set shape(value: IconShape) {
    this.shapeValue = value;
    this.changed();
  }

  get size(): number {
    return this.sizeValue;
  }

  set size(value: number) {
    this.sizeValue = finiteNumber('Icon.size', value);
    this.changed();
  }

  /** A copy of the colour. Set a new colour to change it. */
  get color(): Color {
    return this.colorValue.clone();
  }

  set color(value: Color) {
    this.colorValue = finiteColor('Icon.color', value);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return { shape: this.shapeValue, size: this.sizeValue, color: this.colorValue.toArray() };
  }
}
