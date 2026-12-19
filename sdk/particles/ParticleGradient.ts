import type { Color } from '../math/Color';

/** A colour, or `[t, colour]` keys over the life of each particle. Colours can go above 1. */
export type ParticleGradient = Color | readonly (readonly [t: number, color: Color])[];
