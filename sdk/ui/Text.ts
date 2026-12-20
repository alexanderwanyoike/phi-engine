import { Element } from './Element';
import { checkFontPath } from './checkFontPath';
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
  /** The default is `body`. */
  size?: TextSize;
  /** The default is `Theme.text`. */
  color?: Color;
}

const OptionFields = Object.keys({
  font: true,
  size: true,
  color: true,
} satisfies Record<keyof TextOptions, true>);

/** Text, such as a label or the night number. `\n` starts a new line. */
export class Text extends Element {
  private textValue: string;

  private fontValue: TextFont;

  private sizeValue: TextSize;

  private colorValue: Color;

  constructor(text: string, options: TextOptions = {}) {
    super('text');
    checkOptions('Text', options, OptionFields, "{ size: 'title' }");
    this.textValue = text;
    this.fontValue = checkFontPath(
      'Text.font',
      options.font === undefined ? Theme.font : options.font,
    );
    this.sizeValue = options.size ?? 'body';
    this.colorValue = finiteColor('Text.color', options.color ?? Theme.text);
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

  get size(): TextSize {
    return this.sizeValue;
  }

  set size(value: TextSize) {
    this.sizeValue = value;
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

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      text: this.textValue,
      font: this.fontValue,
      size: this.sizeValue,
      color: this.colorValue.toArray(),
    };
  }
}
