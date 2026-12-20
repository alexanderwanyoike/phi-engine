import type { GameNames } from '../game';
import type { ModelPath } from '../assets/ModelPath';

type MarkerMap = GameNames extends { markers: infer K } ? K : Record<never, never>;

/** Marker names of the model, from the scene and prefab files that place it. */
export type MarkerName<M extends ModelPath> = M extends keyof MarkerMap
  ? keyof MarkerMap[M] & string
  : never;

/** The clips that have the marker `N` on the model `M`. */
export type MarkerClip<M extends ModelPath, N extends MarkerName<M>> = M extends keyof MarkerMap
  ? N extends keyof MarkerMap[M]
    ? MarkerMap[M][N] & string
    : never
  : never;
