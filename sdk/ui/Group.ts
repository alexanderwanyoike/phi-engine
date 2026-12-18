import { Container } from './Container';
import { Theme } from './Theme';
import { finiteColor } from './finiteColor';
import { finiteNumber } from './finiteNumber';
import type { Color } from '../math/Color';
import type { Align } from './Align';
import type { ContainerOptions } from './ContainerOptions';
import { checkOptions } from '../runtime/checkOptions';
import type { Element } from './Element';
import type { WireValue } from './WireValue';

const OptionFields = Object.keys({
  gap: true,
  padding: true,
  align: true,
  wrap: true,
  background: true,
  cornerRadius: true,
} satisfies Record<keyof ContainerOptions, true>);

/** The properties that a row and a column share. */
export abstract class Group extends Container {
  private gapValue: number;

  private paddingValue: number;

  private alignValue: Align;

  private wrapValue: boolean;

  private backgroundValue: Color | null;

  private cornerRadiusValue: number;

  protected constructor(
    kind: 'row' | 'column',
    options: ContainerOptions,
    children: readonly Element[],
  ) {
    checkOptions(kind === 'row' ? 'Row' : 'Column', options, OptionFields, '{ gap: 8 }');
    super(kind, children);
    this.gapValue = finiteNumber('gap', options.gap ?? Theme.gap);
    this.paddingValue = finiteNumber('padding', options.padding ?? 0);
    this.alignValue = options.align ?? 'start';
    this.wrapValue = options.wrap ?? false;
    this.backgroundValue = options.background
      ? finiteColor('background', options.background)
      : null;
    this.cornerRadiusValue = finiteNumber(
      'cornerRadius',
      options.cornerRadius ?? Theme.cornerRadius,
    );
  }

  get gap(): number {
    return this.gapValue;
  }

  set gap(value: number) {
    this.gapValue = finiteNumber('gap', value);
    this.changed();
  }

  get padding(): number {
    return this.paddingValue;
  }

  set padding(value: number) {
    this.paddingValue = finiteNumber('padding', value);
    this.changed();
  }

  get align(): Align {
    return this.alignValue;
  }

  set align(value: Align) {
    this.alignValue = value;
    this.changed();
  }

  get wrap(): boolean {
    return this.wrapValue;
  }

  set wrap(value: boolean) {
    this.wrapValue = value;
    this.changed();
  }

  /** A copy of the background colour. Set a new colour to change it. */
  get background(): Color | null {
    return this.backgroundValue?.clone() ?? null;
  }

  set background(value: Color | null) {
    this.backgroundValue = value ? finiteColor('background', value) : null;
    this.changed();
  }

  get cornerRadius(): number {
    return this.cornerRadiusValue;
  }

  set cornerRadius(value: number) {
    this.cornerRadiusValue = finiteNumber('cornerRadius', value);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      gap: this.gapValue,
      padding: this.paddingValue,
      align: this.alignValue,
      wrap: this.wrapValue,
      background: this.backgroundValue?.toArray() ?? null,
      corner_radius: this.cornerRadiusValue,
    };
  }
}
