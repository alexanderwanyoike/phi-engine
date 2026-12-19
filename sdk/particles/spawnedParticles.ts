import type { ParticlesWire, SpawnParticlesWire } from '../runtime/ParticlesWire';

/**
 * The state of spawned particles until the next step gives the state from Rust. The emitter
 * names are not known before the effect loads.
 */
export function spawnedParticles(spawn: SpawnParticlesWire): ParticlesWire {
  return {
    effect: spawn.effect,
    playing: spawn.playing ?? true,
    finished: false,
    tint: spawn.tint ?? [1, 1, 1, 1],
    emitters: [],
    error: null,
  };
}
