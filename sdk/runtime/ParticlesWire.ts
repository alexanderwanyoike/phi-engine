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
  /** The first patch of the entity that the effect refused at the last step. */
  error: string | null;
}

export interface ParticlesUpdateWire {
  id: number;
  /** `null` when the entity no longer has Particles. */
  particles: ParticlesWire | null;
}

/** The `particles` field of a scene file. */
export interface SpawnParticlesWire {
  effect: string;
  playing?: boolean;
  seed?: number;
  tint?: [number, number, number, number];
  despawn_when_done?: boolean;
  emitters?: Record<string, Record<string, unknown>>;
}

export interface SetParticlesWire {
  id: number;
  playing?: boolean;
  tint?: [number, number, number, number];
  reset?: boolean;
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
