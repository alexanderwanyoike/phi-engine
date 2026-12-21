import { Control, type ControlOptions } from './Control';
import { Theme } from './Theme';
import { finiteColor } from './finiteColor';
import { finiteNumber } from './finiteNumber';
import type { Color } from '../math/Color';
import type { WireValue } from './WireValue';

export interface SliderOptions extends ControlOptions {
  /** The default is 0. */
  min?: number;
  /** The default is 1. */
  max?: number;
  /** The change of one press of left or right. The default is 0.1. */
  step?: number;
  /** From `min` to `max`. The default is `min`. */
  value?: number;
  /** The width of the track in UI units. The default is `Theme.sliderWidth`. */
  width?: number;
  /** The colour of the empty part of the track. The default is `Theme.sliderTrack`. */
  track?: Color;
}

interface Range {
  min: number;
  max: number;
  step: number;
  value: number;
}

/** Gives the range if it makes a slider. Rust makes the same checks. */
function checkedRange(range: Range): Range {
  const { min, max, step, value } = range;
  (['min', 'max', 'step', 'value'] as const).forEach((name) => {
    finiteNumber(`Slider.${name}`, range[name]);
  });
  if (min >= max) {
    throw new Error(`Slider.min must be less than Slider.max, not ${min} and ${max}.`);
  }
  if (step <= 0) {
    throw new Error(`Slider.step must be more than 0, not ${step}.`);
  }
  if (value < min || value > max) {
    throw new Error(`Slider.value must be from ${min} to ${max}, not ${value}.`);
  }
  return range;
}

const OptionFields = Object.keys({
  background: true,
  color: true,
  font: true,
  min: true,
  max: true,
  step: true,
  value: true,
  width: true,
  track: true,
} satisfies Record<keyof SliderOptions, true>);

/**
 * A slider with a label, such as a volume from 0 to 100. The thumb on the track shows the
 * value. While it has the focus, left and right change the value by one step, and up and down
 * move the focus. A click or a drag on the track sets the value at the nearest step.
 */
export class Slider extends Control {
  /** Phi calls it with the new value when the player changes the slider. */
  onChange: (value: number) => void;

  private range: Range;

  private widthValue: number;

  private trackValue: Color;

  constructor(label: string, onChange: (value: number) => void, options: SliderOptions = {}) {
    super('slider', 'Slider', label, options, OptionFields);
    this.onChange = onChange;
    const min = options.min ?? 0;
    this.range = checkedRange({
      min,
      max: options.max ?? 1,
      step: options.step ?? 0.1,
      value: options.value ?? min,
    });
    this.widthValue = finiteNumber('Slider.width', options.width ?? Theme.sliderWidth);
    this.trackValue = finiteColor('Slider.track', options.track ?? Theme.sliderTrack);
  }

  get min(): number {
    return this.range.min;
  }

  /** The value must stay from `min` to `max`, so change the value first when it would not. */
  set min(min: number) {
    this.setRange({ ...this.range, min });
  }

  get max(): number {
    return this.range.max;
  }

  /** The value must stay from `min` to `max`, so change the value first when it would not. */
  set max(max: number) {
    this.setRange({ ...this.range, max });
  }

  get step(): number {
    return this.range.step;
  }

  set step(step: number) {
    this.setRange({ ...this.range, step });
  }

  /** From `min` to `max`. */
  get value(): number {
    return this.range.value;
  }

  set value(value: number) {
    this.setRange({ ...this.range, value });
  }

  /** The width of the track in UI units. */
  get width(): number {
    return this.widthValue;
  }

  set width(value: number) {
    this.widthValue = finiteNumber('Slider.width', value);
    this.changed();
  }

  /** A copy of the colour of the empty part of the track. Set a new colour to change it. */
  get track(): Color {
    return this.trackValue.clone();
  }

  set track(value: Color) {
    this.trackValue = finiteColor('Slider.track', value);
    this.changed();
  }

  /** @internal */
  change(value: boolean | number): void {
    // Rust made the event from the range of the last frame, and a script can change the
    // range before the event arrives.
    if (typeof value !== 'number' || value < this.range.min || value > this.range.max) return;
    this.value = value;
    this.onChange(value);
  }

  private setRange(range: Range): void {
    this.range = checkedRange(range);
    this.changed();
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      min: this.range.min,
      max: this.range.max,
      step: this.range.step,
      value: this.range.value,
      track_width: this.widthValue,
      track: this.trackValue.toArray(),
      ...this.lookProps(),
    };
  }
}
