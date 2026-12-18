import type { EngineOutputBus } from '../runtime/EngineOutputBus';

/** The commands that Particles and its emitters send. */
export type ParticlesBus = Pick<
  EngineOutputBus,
  'setParticles' | 'clearParticles' | 'setParticleEmitter' | 'burstParticles'
>;
