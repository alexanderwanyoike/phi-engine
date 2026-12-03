/**
 * An action of the player on one element, as Rust gives it in the step data. The value of a
 * change is a boolean for a toggle, a number for a slider and an option index for a choice.
 */
export type UiEventWire =
  { id: number; kind: 'press' } | { id: number; kind: 'change'; value: boolean | number };
