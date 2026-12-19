import type { EffectPath } from '../assets/EffectPath';
import type { ParticlesOptions } from './ParticlesOptions';

/**
 * The particles of a blueprint: one options type for each effect, so that the emitter names
 * follow the effect. TypeScript matches a path that is not a literal to a union member only up to
 * 25 effects, so the last member takes any effect path with no emitter patches.
 */
export type BlueprintParticles<E extends EffectPath = EffectPath> =
  | (E extends EffectPath ? ParticlesOptions<E> : never)
  | (Omit<ParticlesOptions, 'emitters'> & { readonly emitters?: never });
