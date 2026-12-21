import { Control, type ControlOptions } from './Control';
import type { WireValue } from './WireValue';

export interface ChoiceOptions extends ControlOptions {
  /** The index of the selected option. The default is 0. */
  selected?: number;
}

/** Gives the selection if it is the index of an option. Rust makes the same checks. */
function checkedSelection(options: readonly string[], selected: number): number {
  if (options.length === 0) throw new Error('Choice.options must have at least one option.');
  if (!Number.isInteger(selected) || selected < 0 || selected >= options.length) {
    throw new Error(
      `Choice.selected must be a whole number from 0 to ${options.length - 1}, not ${selected}.`,
    );
  }
  return selected;
}

const OptionFields = Object.keys({
  background: true,
  color: true,
  font: true,
  selected: true,
} satisfies Record<keyof ChoiceOptions, true>);

/**
 * A choice with a label and a list of options, such as a text size of 100%, 150% or 200%. It
 * shows the selected option between two arrows. While it has the focus, left and right select
 * the option before or after it, and up and down move the focus. A click on an arrow selects
 * the option in its direction. The list does not wrap, and an end has no arrow.
 */
export class Choice extends Control {
  /** Phi calls it with the index of the new option when the player changes the choice. */
  onChange: (selected: number) => void;

  private optionList: readonly string[];

  private selectedIndex: number;

  constructor(
    label: string,
    options: readonly string[],
    onChange: (selected: number) => void,
    choiceOptions: ChoiceOptions = {},
  ) {
    super('choice', 'Choice', label, choiceOptions, OptionFields);
    this.onChange = onChange;
    this.optionList = [...options];
    this.selectedIndex = checkedSelection(this.optionList, choiceOptions.selected ?? 0);
  }

  /** A copy of the options. The selection must stay the index of an option. */
  get options(): readonly string[] {
    return [...this.optionList];
  }

  set options(options: readonly string[]) {
    checkedSelection(options, this.selectedIndex);
    this.optionList = [...options];
    this.changed();
  }

  /** The index of the selected option. */
  get selected(): number {
    return this.selectedIndex;
  }

  set selected(selected: number) {
    this.selectedIndex = checkedSelection(this.optionList, selected);
    this.changed();
  }

  /** @internal */
  change(value: boolean | number): void {
    // Rust made the event from the options of the last frame, and a script can change the
    // options before the event arrives.
    if (typeof value !== 'number' || value >= this.optionList.length) return;
    this.selected = value;
    this.onChange(value);
  }

  /** @internal */
  wireProps(): Record<string, WireValue> {
    return {
      options: this.optionList,
      selected: this.selectedIndex,
      font: this.font,
      ...this.lookProps(),
    };
  }
}
