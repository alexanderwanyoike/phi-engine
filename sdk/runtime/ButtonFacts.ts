/**
 * The facts of one button in the current phase. In `onFixedUpdate` they follow the fixed steps,
 * and in `onUpdate` they follow the frames.
 */
export interface ButtonFacts {
  /** The button is down in this fixed step or frame. */
  readonly down: boolean;
  /** This fixed step or frame shows the press. */
  readonly pressed: boolean;
  /** This fixed step or frame shows the release. */
  readonly released: boolean;
}
