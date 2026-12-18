import { Element } from './Element';
import { finiteNumber } from './finiteNumber';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface SpacerOptions {
  /** The length along the direction of the parent, in UI units. The default is 0. */
  size?: number;
  /** Also takes the free space of the parent. The default is false. */
  grow?: boolean;
}

const OptionFields = Object.keys({
  size: true,
  grow: true,
} satisfies Record<keyof SpacerOptions, true>);

/** Empty space in a row or a column. */
export class Spacer extends Element {
  private sizeValue: number;

  private growValue: boolean;

  constructor(options: SpacerOptions = {}) {
    super('spacer');
    checkOptions('Spacer', options, OptionFields, '{ grow: true }');
    this.sizeValue = finiteNumber('Spacer.size', options.size ?? 0);
    this.growValue = options.grow ?? false;
  }

  get size(): number {
    return this.sizeValue;
  }

  set size(value: number) {
    this.sizeValue = finiteNumber('Spacer.size', value);
    this.changed();
  }

  get grow(): boolean {
    return this.growValue;
  }

  set grow(value: boolean) {
    this.growValue = value;
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return { size: this.sizeValue, grow: this.growValue };
  }
}
