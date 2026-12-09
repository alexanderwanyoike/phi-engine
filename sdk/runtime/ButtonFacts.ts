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
  /** The fixed step of the last press. */
  readonly pressedStep: number | null;
  /** The fixed step of the last release. */
  readonly releasedStep: number | null;
  /** The number of the last fixed step. */
  readonly step: number;
  /** The duration of a fixed step, in seconds. */
  readonly fixedDelta: number;
}
