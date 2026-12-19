export interface EmitterStatusWire {
  name: string;
  emitting: boolean;
  count: number;
}

export interface ParticlesWire {
  effect: string | null;
  playing: boolean;
  finished: boolean;
  tint: [number, number, number, number];
  /** In the order of the effect file. */
  emitters: readonly EmitterStatusWire[];
}

export interface ParticlesUpdateWire {
  id: number;
  /** `null` when the entity no longer has Particles. */
  particles: ParticlesWire | null;
}

export interface SetParticlesWire {
  id: number;
  playing?: boolean;
  tint?: [number, number, number, number];
}

export interface ClearParticlesWire {
  id: number;
}

export interface SetParticleEmitterWire {
  id: number;
  emitter: string;
  /** The emitter fields of an effect file. */
  set?: Record<string, unknown>;
  reset?: boolean;
}

export interface BurstParticlesWire {
  id: number;
  emitter: string;
  count: number;
}
