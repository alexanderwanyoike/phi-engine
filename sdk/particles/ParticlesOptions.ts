import type { EffectPath } from '../assets/EffectPath';
import type { Color } from '../math/Color';
import type { EmitterName } from './EmitterName';
import type { EmitterPatch } from './EmitterPatch';

/** The particles of a spawned entity. Only `effect` is needed. */
export interface ParticlesOptions<E extends EffectPath = EffectPath> {
  readonly effect: E;
  /** True by default. */
  readonly playing?: boolean;
  /** A whole number. With no seed, the engine gives the next seed in spawn order. */
  readonly seed?: number;
  readonly tint?: Color;
  /** Despawns the entity when the effect finishes. */
  readonly despawnWhenDone?: boolean;
  /** The values of each emitter for this entity only, over the effect file. */
  readonly emitters?: Readonly<Partial<Record<EmitterName<E>, EmitterPatch>>>;
}
