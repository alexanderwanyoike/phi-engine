/**
 * The facts of one button in the current phase. In `onFixedUpdate` they follow the fixed steps,
 * and in `onUpdate` they follow the frames. The press and release steps are always fixed steps.
 */
export interface ButtonFacts {
  /** The button is down in this fixed step or frame. */
  readonly down: boolean;
  /** This fixed step or frame shows the press. */
  readonly pressed: boolean;
  /** This fixed step or frame shows the release. */
  readonly released: boolean;
  /** The fixed step that showed the last press, or `null`. */
  readonly pressedStep: number | null;
  /** The fixed step that showed the last release, or `null`. */
  readonly releasedStep: number | null;
  /** The number of this fixed step, or of the last fixed step in `onUpdate`. */
  readonly step: number;
  /** The game time of one fixed step, in seconds. */
  readonly fixedDelta: number;
}
