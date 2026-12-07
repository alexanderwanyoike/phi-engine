/** The facts of one button in the step data, as `ButtonRecord` in `phi_input` gives them. */
export interface ButtonRecordWire {
  down: boolean;
  pressed: boolean;
  released: boolean;
  pressed_step: number | null;
  released_step: number | null;
}
