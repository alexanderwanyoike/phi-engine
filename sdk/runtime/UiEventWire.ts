/** An action of the player on one element, as Rust gives it in the step data. */
export interface UiEventWire {
  id: number;
  kind: 'press';
}
