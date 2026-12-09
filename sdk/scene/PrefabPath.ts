import type { GameNames } from '../game/GameNames';

export type PrefabPath = GameNames extends { prefabs: infer Path extends string } ? Path : never;
