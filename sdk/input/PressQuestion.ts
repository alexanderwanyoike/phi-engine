import type { ButtonFacts } from '../runtime/ButtonFacts';
import { answer } from '../runtime/internal';

/** A question about a button. Use a value from `Press`. */
export interface PressQuestion<A extends boolean | number> {
  /** @hidden */
  readonly [answer]: (facts: ButtonFacts) => A;
}
