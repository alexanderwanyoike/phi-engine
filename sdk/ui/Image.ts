import { Element } from './Element';
import { finiteColor } from './finiteColor';
import { Color } from '../math/Color';
import { copyTextureLink, wireTextureLink, type TextureLink } from '../render/TextureLink';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface ImageOptions {
  /** The width in UI units. */
  width: number;
  /** The height in UI units. */
  height: number;
  /** The default is white. */
  tint?: Color;
}

function positiveSize(property: string, value: number): number {
  const size = Math.fround(value);
  if (!Number.isFinite(value) || !Number.isFinite(size) || size <= 0) {
    throw new RangeError(`${property} needs a finite size above 0, such as 160. It got ${value}.`);
  }
  return value;
}

const OptionFields = Object.keys({
  width: true,
  height: true,
  tint: true,
} satisfies Record<keyof ImageOptions, true>);

/** An image file or a render texture in a box. */
export class Image extends Element {
  private sourceValue: TextureLink;

  private widthValue: number;

  private heightValue: number;

  private tintValue: Color;

  constructor(source: TextureLink, options: ImageOptions) {
    super('image');
    checkOptions('Image', options, OptionFields, '{ width: 160, height: 90 }');
    this.sourceValue = copyTextureLink<'image'>('Image.source', source);
    this.widthValue = positiveSize('Image.width', options.width);
    this.heightValue = positiveSize('Image.height', options.height);
    this.tintValue = finiteColor('Image.tint', options.tint ?? Color.White);
  }

  get source(): TextureLink {
    return copyTextureLink<'image'>('Image.source', this.sourceValue);
  }

  set source(value: TextureLink) {
    this.sourceValue = copyTextureLink<'image'>('Image.source', value);
    this.changed();
  }

  get width(): number {
    return this.widthValue;
  }

  set width(value: number) {
    this.widthValue = positiveSize('Image.width', value);
    this.changed();
  }

  get height(): number {
    return this.heightValue;
  }

  set height(value: number) {
    this.heightValue = positiveSize('Image.height', value);
    this.changed();
  }

  /** A copy of the tint. Set a new colour to change it. */
  get tint(): Color {
    return this.tintValue.clone();
  }

  set tint(value: Color) {
    this.tintValue = finiteColor('Image.tint', value);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      source: wireTextureLink<'image'>(this.sourceValue),
      width: this.widthValue,
      height: this.heightValue,
      tint: this.tintValue.toArray(),
    };
  }
}
