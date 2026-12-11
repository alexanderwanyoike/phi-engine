import type { GameNames } from '../game';
import type { ModelPath } from '../assets/ModelPath';

type ClipMap = GameNames extends { clips: infer C } ? C : Record<never, never>;

/** Clip names declared in the model file. */
export type ClipName<M extends ModelPath> = M extends keyof ClipMap
  ? ClipMap[M] extends string
    ? ClipMap[M]
    : never
  : never;
