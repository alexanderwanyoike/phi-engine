import { animatorKey } from '../runtime/internal';

export interface AnimatorKey<M extends string, L extends string = never> {
  readonly [animatorKey]: true;
  readonly model: M;
  /** The bones of each declared layer. */
  readonly layers: Readonly<Record<L, readonly string[]>>;
}
