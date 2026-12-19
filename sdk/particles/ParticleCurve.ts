/** `[t, value]` keys, with `t` from 0 (birth) to 1 (death) in order. The blend is linear. */
export type ParticleCurve = readonly (readonly [t: number, value: number])[];
