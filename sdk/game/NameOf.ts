// phi-names.d.ts augments the module "phi-engine/game", which is index.ts. TypeScript merges
// an augmentation only when its module is in the program, and a game that imports nothing from
// phi-engine/game would not load index.ts. This import loads it with each name type.
import type { GameNames } from '.';

/** The names of one kind in GameNames, or never if the game has none. */
export type NameOf<K extends string> =
  GameNames extends Record<K, infer N extends string> ? N : never;
