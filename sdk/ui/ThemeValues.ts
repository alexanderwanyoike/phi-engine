import { Color } from '../math/Color';
import { checkFontPath } from './checkFontPath';
import type { TextFont } from './FontPath';

/** An opaque sRGB colour from a CSS hex value, such as `0x15191b`. */
function hex(rgb: number): Color {
  return new Color(
    Math.floor(rgb / 0x10000) / 255,
    (Math.floor(rgb / 0x100) % 0x100) / 255,
    (rgb % 0x100) / 255,
  );
}

/**
 * The default colours and sizes of new elements. Change them at the start of the game, before
 * a component makes its elements. Colours are sRGB, as in CSS. Sizes are in UI units.
 */
export class ThemeValues {
  private fontValue: TextFont = null;

  /**
   * The font of text, button labels and controls: a font file of `[ui] fonts`, or null for the
   * engine font.
   */
  get font(): TextFont {
    return this.fontValue;
  }

  set font(value: TextFont) {
    this.fontValue = checkFontPath('Theme.font', value);
  }

  /** The colour of text. It has a contrast of 15.3:1 on `panel`. */
  text = hex(0xf2eee6);

  /** A background colour for a row or a column, such as a HUD panel. */
  panel = hex(0x15191b);

  /** The filled part of a bar. It has a contrast of 4.8:1 on `barTrack`. */
  barFill = hex(0xd98a4e);

  /** The empty part of a bar. */
  barTrack = hex(0x2b3134);

  /**
   * The background of a button, a toggle, a slider and a choice. `text` has a contrast of
   * 11.4:1 on it.
   */
  buttonBackground = hex(0x2b3134);

  /** The empty part of the track of a slider. `text` has a contrast of 15.3:1 on it. */
  sliderTrack = hex(0x15191b);

  /** The label of a disabled button. It has a contrast of 5:1 on `buttonBackground`. */
  disabledText = hex(0x9aa29d);

  /** The space between the edge of a button or another control and its label. */
  buttonPadding = 12;

  /** The space between the children of a row or a column. */
  gap = 8;

  /** The corner radius of a row or a column with a background. */
  cornerRadius = 8;

  barWidth = 240;

  barHeight = 16;

  /** The width of the track of a slider. */
  sliderWidth = 240;

  iconSize = 24;
}
