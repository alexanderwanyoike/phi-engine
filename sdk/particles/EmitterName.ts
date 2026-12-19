import type { GameNames } from '../game';
import type { EffectPath } from '../assets/EffectPath';

type EmitterMap = GameNames extends { emitters: infer C } ? C : Record<never, never>;

/** Emitter names declared in the effect file. */
export type EmitterName<E extends EffectPath> = E extends keyof EmitterMap
  ? EmitterMap[E] extends string
    ? EmitterMap[E]
    : never
  : never;
