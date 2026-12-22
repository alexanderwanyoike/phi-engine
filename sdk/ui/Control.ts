import { Element } from './Element';
import { checkFontPath } from './checkFontPath';
import { Text } from './Text';
import { Theme } from './Theme';
import { finiteColor } from './finiteColor';
import type { Color } from '../math/Color';
import type { TextFont } from './FontPath';
import type { ElementKind } from './ElementKind';
import type { WireValue } from './WireValue';
import { checkOptions } from '../runtime/checkOptions';

/** The look of a toggle, a slider or a choice. */
export interface ControlOptions {
  /** The default is `Theme.buttonBackground`. */
  background?: Color;
  /** The colour of the marks that show the value. The default is `Theme.text`. */
  color?: Color;
  /** The font of the label, and of the options of a choice. The default is `Theme.font`. */
  font?: TextFont;
}

/**
 * The base of a control that has a label and a value: a toggle, a slider or a choice. The
 * player changes the value of the focused control with the UI actions or the mouse. Phi then
 * sets the new value and calls `onChange`, before `onUpdate()` of the step.
 */
export abstract class Control extends Element {
  private readonly labelText: Text;

  private backgroundValue: Color;

  private colorValue: Color;

  private readonly cornerRadius = Theme.cornerRadius;

  private readonly padding = Theme.buttonPadding;

  /** The name of the class in error messages, such as `Toggle`. */
  protected readonly typeName: string;

  protected constructor(
    kind: ElementKind,
    typeName: string,
    label: string,
    options: ControlOptions,
    fields: readonly string[],
  ) {
    super(kind);
    checkOptions(typeName, options, fields, '{ color: Theme.text }');
    this.typeName = typeName;
    this.backgroundValue = finiteColor(
      `${typeName}.background`,
      options.background ?? Theme.buttonBackground,
    );
    this.colorValue = finiteColor(`${typeName}.color`, options.color ?? Theme.text);
    this.labelText = new Text(label, {
      font: checkFontPath(
        `${typeName}.font`,
        options.font === undefined ? Theme.font : options.font,
      ),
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
    this.labelText.font = checkFontPath(`${this.typeName}.font`, value);
    this.changed();
  }

  /** A copy of the background colour. Set a new colour to change it. */
  get background(): Color {
    return this.backgroundValue.clone();
  }

  set background(value: Color) {
    this.backgroundValue = finiteColor(`${this.typeName}.background`, value);
    this.changed();
  }

  /** A copy of the colour of the marks. Set a new colour to change it. */
  get color(): Color {
    return this.colorValue.clone();
  }

  set color(value: Color) {
    this.colorValue = finiteColor(`${this.typeName}.color`, value);
    this.changed();
  }

  /** Sets the value that the player gave, and calls `onChange`. @internal */
  abstract change(value: boolean | number): void;

  /** The properties that all controls have, as Rust gets them. */
  protected lookProps(): Record<string, WireValue> {
    return {
      background: this.backgroundValue.toArray(),
      color: this.colorValue.toArray(),
      corner_radius: this.cornerRadius,
      padding: this.padding,
    };
  }
}
