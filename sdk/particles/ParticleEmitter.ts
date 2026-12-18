import { createEmitter } from '../runtime/internal';
import type { EmitterHost } from './EmitterHost';

/**
 * One emitter of the effect of an entity. The getters read the state from the start of the
 * script phase.
 */
export class ParticleEmitter {
  private constructor(
    readonly name: string,
    private readonly host: EmitterHost,
  ) {}

  /** @hidden */
  static [createEmitter](name: string, host: EmitterHost): ParticleEmitter {
    return new ParticleEmitter(name, host);
  }

  /** The live particles of the emitter. */
  get count(): number {
    return this.host.status(this.name)?.count ?? 0;
  }

  /** True when the emitter spawns while the effect plays. */
  get emitting(): boolean {
    return this.host.status(this.name)?.emitting ?? false;
  }
}
