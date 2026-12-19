import type { EmitterStatusWire } from '../runtime/ParticlesWire';
import type { Entity } from '../scene/Entity';
import type { ParticlesBus } from './ParticlesBus';

/** @hidden The part of Particles that an emitter uses. */
export interface EmitterHost {
  readonly owner: Entity;
  readonly bus: ParticlesBus;
  /** The state of the emitter from the start of the phase, or undefined before the effect loads. */
  status(name: string): EmitterStatusWire | undefined;
}
