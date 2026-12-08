import type { ButtonFacts } from '../runtime/ButtonFacts';
import { answer } from '../runtime/internal';
import type { PressQuestion } from './PressQuestion';

function question<A extends boolean | number>(ask: (facts: ButtonFacts) => A): PressQuestion<A> {
  return Object.freeze({ [answer]: ask });
}

function stepDown({ pressedStep, releasedStep }: ButtonFacts): boolean {
  return pressedStep !== null && (releasedStep === null || pressedStep > releasedStep);
}

function stepsSincePress({ step, pressedStep }: ButtonFacts): number {
  return step - (pressedStep ?? step);
}

function wholeSteps(name: string, seconds: number): (fixedDelta: number) => number {
  if (!Number.isFinite(seconds) || seconds < 0) {
    throw new RangeError(
      `${name} needs a time of 0 seconds or more, such as 0.5. It got ${seconds}.`,
    );
  }
  return (fixedDelta) => Math.round(seconds / fixedDelta);
}

/** Questions about the state and timing of a button. */
export const Press = Object.freeze({
  /** True while the button is down in this phase. */
  IsDown: question((facts) => facts.down),
  /** True in the frame or fixed step that shows the press. */
  WasPressed: question((facts) => facts.pressed),
  /** True in the frame or fixed step that shows the release. */
  WasReleased: question((facts) => facts.released),
  /** Game seconds since the press at the last fixed step. Gives zero if the button was up. */
  HeldTime: question((facts) => (stepDown(facts) ? stepsSincePress(facts) * facts.fixedDelta : 0)),
  /**
   * True if the button was down in the last fixed step and held for at least this game time.
   * Phi rounds the given seconds to the nearest whole fixed step.
   */
  HeldFor: (seconds: number): PressQuestion<boolean> => {
    const limitInSteps = wholeSteps('Press.HeldFor', seconds);
    return question(
      (facts) => stepDown(facts) && stepsSincePress(facts) >= limitInSteps(facts.fixedDelta),
    );
  },
  /**
   * True if the last press was within this game time at the last fixed step.
   * The button can be up. Phi rounds the given seconds to the nearest whole fixed step.
   */
  PressedWithin: (seconds: number): PressQuestion<boolean> => {
    const limitInSteps = wholeSteps('Press.PressedWithin', seconds);
    return question(
      (facts) =>
        facts.pressedStep !== null && stepsSincePress(facts) <= limitInSteps(facts.fixedDelta),
    );
  },
});
