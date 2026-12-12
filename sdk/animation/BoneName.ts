import type { GameNames } from '../game';
import type { ModelPath } from '../assets/ModelPath';

type BoneMap = GameNames extends { bones: infer B } ? B : Record<never, never>;

/** Node names of the model that a layer can use as bones. */
export type BoneName<M extends ModelPath> = M extends keyof BoneMap
  ? BoneMap[M] extends string
    ? BoneMap[M]
    : never
  : never;
