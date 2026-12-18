import type { EffectPath } from '../assets/EffectPath';
import { Color } from '../math/Color';
import type { ParticlesWire } from '../runtime/ParticlesWire';
import { createEmitter, createParticles, particlesKey, updateParticles } from '../runtime/internal';
import type { Entity } from '../scene/Entity';
import type { EmitterHost } from './EmitterHost';
import type { EmitterName } from './EmitterName';
import { ParticleEmitter } from './ParticleEmitter';
import type { ParticlesBus } from './ParticlesBus';
import type { ParticlesKey } from './ParticlesKey';

/**
 * The effect file that an entity plays. The getters read the state from the start of the
 * script phase, so a call shows in them in the next phase.
 */
export class Particles<E extends EffectPath = EffectPath> {
  #state: ParticlesWire;

  readonly #emitters = new Map<string, ParticleEmitter>();

  readonly #host: EmitterHost;

  private constructor(
    private readonly owner: Entity,
    state: ParticlesWire,
    private readonly bus: ParticlesBus,
  ) {
    this.#state = state;
    this.#host = {
      owner,
      bus,
      status: (name) => this.#state.emitters.find((emitter) => emitter.name === name),
    };
  }

  /** Gives the typed particles key for the effect path. */
  static of<E extends EffectPath>(effect: E): ParticlesKey<E> {
    return Object.freeze({ [particlesKey]: true as const, effect });
  }

  /** @hidden */
  static [createParticles](owner: Entity, state: ParticlesWire, bus: ParticlesBus): Particles {
    return new Particles(owner, state, bus);
  }

  /** @hidden */
  [updateParticles](state: ParticlesWire): void {
    this.#state = state;
  }

  /** Path of the effect file. */
  get effect(): E {
    return this.#state.effect as E;
  }

  /** True while the emitters can spawn. */
  get playing(): boolean {
    return this.#state.playing;
  }

  /** True when no emitter can spawn again and no particle lives. */
  get finished(): boolean {
    return this.#state.finished;
  }

  /** Multiplies the colour of each particle. */
  get tint(): Color {
    const [r, g, b, a] = this.#state.tint;
    return Object.freeze(new Color(r, g, b, a));
  }

  set tint(value: Color) {
    this.bus.setParticles({ id: this.owner.id, tint: [value.r, value.g, value.b, value.a] });
  }

  /** Gives the emitter with the name from the effect file. */
  emitter(name: EmitterName<E>): ParticleEmitter {
    let emitter = this.#emitters.get(name);
    if (!emitter) {
      emitter = ParticleEmitter[createEmitter](name, this.#host);
      this.#emitters.set(name, emitter);
    }
    return emitter;
  }

  /** Lets the emitters spawn. A finished effect starts again. */
  play(): void {
    this.bus.setParticles({ id: this.owner.id, playing: true });
  }

  /** Stops the spawns. The live particles finish their life. */
  stop(): void {
    this.bus.setParticles({ id: this.owner.id, playing: false });
  }

  /** Removes the live particles at once. */
  clear(): void {
    this.bus.clearParticles({ id: this.owner.id });
  }
}
