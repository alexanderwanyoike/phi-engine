import { Element } from './Element';
import { finiteColor } from './finiteColor';
import { finiteNumber } from './finiteNumber';
import { Theme } from './Theme';
import type { Color } from '../math/Color';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface BarOptions {
  /** The filled part, from 0 to 1. The default is 1. */
  value?: number;
  /** The default is `Theme.barWidth`. */
  width?: number;
  /** The default is `Theme.barHeight`. */
  height?: number;
  /** The default is `Theme.barFill`. */
  fill?: Color;
  /** The default is `Theme.barTrack`. */
  track?: Color;
}

const OptionFields = Object.keys({
  value: true,
  width: true,
  height: true,
  fill: true,
  track: true,
} satisfies Record<keyof BarOptions, true>);

/** A bar that shows a value from 0 to 1, such as the oil of a lantern. Lengths are in UI units. */
export class Bar extends Element {
  private level: number;

  private widthValue: number;

  private heightValue: number;

  private fillValue: Color;

  private trackValue: Color;

  constructor(options: BarOptions = {}) {
    super('bar');
    checkOptions('Bar', options, OptionFields, '{ value: 0.5 }');
    this.level = finiteNumber('Bar.value', options.value ?? 1);
    this.widthValue = finiteNumber('Bar.width', options.width ?? Theme.barWidth);
    this.heightValue = finiteNumber('Bar.height', options.height ?? Theme.barHeight);
    this.fillValue = finiteColor('Bar.fill', options.fill ?? Theme.barFill);
    this.trackValue = finiteColor('Bar.track', options.track ?? Theme.barTrack);
  }

  /** The filled part, from 0 to 1. */
  get value(): number {
    return this.level;
  }

  set value(value: number) {
    this.level = finiteNumber('Bar.value', value);
    this.changed();
  }

  get width(): number {
    return this.widthValue;
  }

  set width(value: number) {
    this.widthValue = finiteNumber('Bar.width', value);
    this.changed();
  }

  get height(): number {
    return this.heightValue;
  }

  set height(value: number) {
    this.heightValue = finiteNumber('Bar.height', value);
    this.changed();
  }

  /** A copy of the fill colour. Set a new colour to change it. */
  get fill(): Color {
    return this.fillValue.clone();
  }

  set fill(value: Color) {
    this.fillValue = finiteColor('Bar.fill', value);
    this.changed();
  }

  /** A copy of the track colour. Set a new colour to change it. */
  get track(): Color {
    return this.trackValue.clone();
  }

  set track(value: Color) {
    this.trackValue = finiteColor('Bar.track', value);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      value: this.level,
      width: this.widthValue,
      height: this.heightValue,
      fill: this.fillValue.toArray(),
      track: this.trackValue.toArray(),
    };
  }
}
