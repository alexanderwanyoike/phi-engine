import type { GameNames } from '../game';

type MaterialMap = GameNames extends { materials: infer M } ? M : Record<never, never>;

/** A material file of this project. */
export type MaterialPath = Extract<keyof MaterialMap, string>;

/** A material file of this project with `"kind": "sky"`. */
export type SkyMaterialPath = {
  [P in MaterialPath]: MaterialMap[P] extends 'sky' ? P : never;
}[MaterialPath];
