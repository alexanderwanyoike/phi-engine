import { Control, type ControlOptions } from './Control';
import type { WireValue } from './WireValue';

export interface ToggleOptions extends ControlOptions {
  /** The default is false. */
  value?: boolean;
}

const OptionFields = Object.keys({
  background: true,
  color: true,
  font: true,
  value: true,
} satisfies Record<keyof ToggleOptions, true>);

/**
 * A toggle with a label, such as Sound on or off. A check mark in its box shows that it is
 * on. The player changes it with accept (Enter, Space or South) while it has the focus, or
 * with a click.
 */
export class Toggle extends Control {
  /** Phi calls it with the new value when the player changes the toggle. */
  onChange: (value: boolean) => void;

  private isOn: boolean;

  constructor(label: string, onChange: (value: boolean) => void, options: ToggleOptions = {}) {
    super('toggle', 'Toggle', label, options, OptionFields);
    this.onChange = onChange;
    this.isOn = options.value ?? false;
  }

  get value(): boolean {
    return this.isOn;
  }

  set value(value: boolean) {
    this.isOn = value;
    this.changed();
  }

  /** @internal */
  change(value: boolean | number): void {
    if (typeof value !== 'boolean') return;
    this.value = value;
    this.onChange(value);
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return { value: this.isOn, ...this.lookProps() };
  }
}
