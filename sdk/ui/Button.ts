import { Element } from './Element';
import { checkFontPath } from './checkFontPath';
import { Text } from './Text';
import { Theme } from './Theme';
import { finiteColor } from './finiteColor';
import type { Color } from '../math/Color';
import type { TextFont } from './FontPath';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

export interface ButtonOptions {
  /** A disabled button cannot take the focus or be pressed. The default is false. */
  disabled?: boolean;
  /** The default is `Theme.buttonBackground`. */
  background?: Color;
  /** The font of the label. The default is `Theme.font`. */
  font?: TextFont;
}

const OptionFields = Object.keys({
  disabled: true,
  background: true,
  font: true,
} satisfies Record<keyof ButtonOptions, true>);

/**
 * A button with a label. The player presses it with accept (Enter, Space or South) while it
 * has the focus, or with a click, which is a press and a release of the left mouse button on
 * it. The arrow keys, the D-pad and the left stick move the focus.
 */
export class Button extends Element {
  /** Phi calls it when the player presses the button, before `onUpdate()` of the step. */
  onPress: () => void;

  private readonly labelText: Text;

  private disabledValue: boolean;

  private backgroundValue: Color;

  private readonly cornerRadius = Theme.cornerRadius;

  private readonly padding = Theme.buttonPadding;

  constructor(label: string, onPress: () => void, options: ButtonOptions = {}) {
    super('button');
    checkOptions('Button', options, OptionFields, '{ disabled: true }');
    this.onPress = onPress;
    this.disabledValue = options.disabled ?? false;
    this.backgroundValue = finiteColor(
      'Button.background',
      options.background ?? Theme.buttonBackground,
    );
    this.labelText = new Text(label, {
      color: this.labelColor(),
      font: checkFontPath('Button.font', options.font === undefined ? Theme.font : options.font),
    });
    this.labelText.setParent(this);
    this.items.push(this.labelText);
  }

  get label(): string {
    return this.labelText.text;
  }

  set label(value: string) {
    this.labelText.text = value;
  }

  /** The font of the label: a font file of `[ui] fonts`, or null for the engine font. */
  get font(): TextFont {
    return this.labelText.font;
  }

  set font(value: TextFont) {
    this.labelText.font = checkFontPath('Button.font', value);
  }

  get disabled(): boolean {
    return this.disabledValue;
  }

  set disabled(value: boolean) {
    this.disabledValue = value;
    this.labelText.color = this.labelColor();
    this.changed();
  }

  /** A copy of the background colour. Set a new colour to change it. */
  get background(): Color {
    return this.backgroundValue.clone();
  }

  set background(value: Color) {
    this.backgroundValue = finiteColor('Button.background', value);
    this.changed();
  }

  /** @internal */
  press(): void {
    this.onPress();
  }

  private labelColor(): Color {
    return this.disabledValue ? Theme.disabledText : Theme.text;
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      disabled: this.disabledValue,
      background: this.backgroundValue.toArray(),
      corner_radius: this.cornerRadius,
      padding: this.padding,
    };
  }
}
