import type { ParticleCurve } from './ParticleCurve';
import type { ParticleRange } from './ParticleRange';

/** A range, or a start range times a curve over the life of each particle. */
export type LifeValue =
  ParticleRange | { readonly start: ParticleRange; readonly curve: ParticleCurve };
