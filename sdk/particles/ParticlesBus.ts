import type { EngineOutputBus } from '../runtime/EngineOutputBus';

/** The commands that Particles sends. */
export type ParticlesBus = Pick<EngineOutputBus, 'setParticles'>;
