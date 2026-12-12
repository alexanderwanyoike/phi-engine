import type { animatorKey, layerBones } from '../runtime/internal';

export interface AnimatorKey<M extends string, L extends string = never> {
  readonly [animatorKey]: true;
  readonly model: M;
  readonly [layerBones]: Readonly<Record<L, readonly string[]>>;
}
