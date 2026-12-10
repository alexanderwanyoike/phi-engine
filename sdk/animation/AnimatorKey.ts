import { animatorKey } from '../runtime/internal';

export interface AnimatorKey<M extends string> {
  readonly [animatorKey]: true;
  readonly model: M;
}
