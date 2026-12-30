import type { GameNames } from '../game';
import type { ModelPath } from '../assets/ModelPath';

type ClothMap = GameNames extends { cloth: infer C } ? C : Record<never, never>;

/** Cloth names of the model, from the `physics_rig` of the scene and prefab files that place it. */
export type ClothName<M extends ModelPath> = M extends keyof ClothMap
  ? ClothMap[M] extends string
    ? ClothMap[M]
    : never
  : never;
