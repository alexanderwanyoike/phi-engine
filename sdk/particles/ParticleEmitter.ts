import { describeOption } from '../runtime/describeOption';
import { createEmitter } from '../runtime/internal';
import type { EmitterHost } from './EmitterHost';
import type { EmitterPatch } from './EmitterPatch';
import { readEmitterPatch } from './readEmitterPatch';

/** The count of a burst is a 32-bit unsigned integer in Rust. */
const MAX_COUNT = 4294967295;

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

  set emitting(value: boolean) {
    if (typeof value !== 'boolean') {
      throw new TypeError(
        `ParticleEmitter.emitting needs true or false. It got ${describeOption(value)}.`,
      );
    }
    this.#send({ set: { emitting: value } });
  }

  /** Spawns `count` particles at the next step, also when the emitter does not emit. */
  burst(count: number): void {
    if (typeof count !== 'number') {
      throw new TypeError(
        `ParticleEmitter.burst needs a number for count, such as 24. It got ${describeOption(count)}.`,
      );
    }
    if (!Number.isInteger(count) || count < 0 || count > MAX_COUNT) {
      throw new RangeError(
        `ParticleEmitter.burst needs a whole count of 0 or more, such as 24. It got ${describeOption(count)}.`,
      );
    }
    const { owner, bus } = this.host;
    bus.burstParticles({ id: owner.id, emitter: this.name, count });
  }

  /** Changes the values of the emitter for this entity only. A value that is not given stays. */
  set(patch: EmitterPatch): void {
    this.#send({ set: readEmitterPatch(patch, 'ParticleEmitter.set') });
  }

  /** Gives the emitter the values of the effect file again, `emitting` too. */
  reset(): void {
    this.#send({ reset: true });
  }

  #send(change: { set?: Record<string, unknown>; reset?: boolean }): void {
    const { owner, bus } = this.host;
    bus.setParticleEmitter({ id: owner.id, emitter: this.name, ...change });
  }
}
