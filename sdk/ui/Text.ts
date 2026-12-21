import { Element } from './Element';
import { checkEmissive } from './checkEmissive';
import { checkFontPath } from './checkFontPath';
import { checkTextSize } from './checkTextSize';
import { finiteColor } from './finiteColor';
import { Theme } from './Theme';
import type { Color } from '../math/Color';
import type { TextFont } from './FontPath';
import type { TextSize } from './TextSize';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface TextOptions {
  /** A font file of `[ui] fonts`, or null for the engine font. The default is `Theme.font`. */
  font?: TextFont;
  /** A token or a letter height in UI units from 18 to 160, such as 64. The default is `body`. */
  size?: TextSize | number;
  /** The default is `Theme.text`. */
  color?: Color;
  /**
   * In a layer with bloom, the text draws with its colour times this value, so a value above 1
   * glows and a value below 1 is darker. A finite number of 0 or more. The default is 1.
   */
  emissive?: number;
}

const OptionFields = Object.keys({
  font: true,
  size: true,
  color: true,
  emissive: true,
} satisfies Record<keyof TextOptions, true>);

/** Text, such as a label or the night number. `\n` starts a new line. */
export class Text extends Element {
  private textValue: string;

  private fontValue: TextFont;

  private sizeValue: TextSize | number;

  private colorValue: Color;

  private emissiveValue: number;

  constructor(text: string, options: TextOptions = {}) {
    super('text');
    checkOptions('Text', options, OptionFields, "{ size: 'title' }");
    this.textValue = text;
    this.fontValue = checkFontPath(
      'Text.font',
      options.font === undefined ? Theme.font : options.font,
    );
    this.sizeValue = checkTextSize('Text.size', options.size ?? 'body');
    this.colorValue = finiteColor('Text.color', options.color ?? Theme.text);
    this.emissiveValue = checkEmissive('Text.emissive', options.emissive ?? 1);
  }

  get text(): string {
    return this.textValue;
  }

  set text(value: string) {
    this.textValue = value;
    this.changed();
  }

  /** The font file of `[ui] fonts`, or null for the engine font. */
  get font(): TextFont {
    return this.fontValue;
  }

  set font(value: TextFont) {
    this.fontValue = checkFontPath('Text.font', value);
    this.changed();
  }

  get size(): TextSize | number {
    return this.sizeValue;
  }

  set size(value: TextSize | number) {
    this.sizeValue = checkTextSize('Text.size', value);
    this.changed();
  }

  /** A copy of the colour. Set a new colour to change it. */
  get color(): Color {
    return this.colorValue.clone();
  }

  set color(value: Color) {
    this.colorValue = finiteColor('Text.color', value);
    this.changed();
  }

  /** The glow of the text in a layer with bloom. 1 draws the text with its own colour. */
  get emissive(): number {
    return this.emissiveValue;
  }

  set emissive(value: number) {
    this.emissiveValue = checkEmissive('Text.emissive', value);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      text: this.textValue,
      font: this.fontValue,
      size: this.sizeValue,
      color: this.colorValue.toArray(),
      emissive: this.emissiveValue,
    };
  }
}
