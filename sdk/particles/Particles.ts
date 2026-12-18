import type { EffectPath } from '../assets/EffectPath';
import type { ParticlesWire } from '../runtime/ParticlesWire';
import { createParticles, particlesKey, updateParticles } from '../runtime/internal';
import type { Entity } from '../scene/Entity';
import type { ParticlesBus } from './ParticlesBus';
import type { ParticlesKey } from './ParticlesKey';

/**
 * The effect file that an entity plays. The getters read the state from the start of the
 * script phase, so a call shows in them in the next phase.
 */
export class Particles<E extends EffectPath = EffectPath> {
  #state: ParticlesWire;

  private constructor(
    private readonly owner: Entity,
    state: ParticlesWire,
    private readonly bus: ParticlesBus,
  ) {
    this.#state = state;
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

  /** Lets the emitters spawn. A finished effect starts again. */
  play(): void {
    this.bus.setParticles({ id: this.owner.id, playing: true });
  }

  /** Stops the spawns. The live particles finish their life. */
  stop(): void {
    this.bus.setParticles({ id: this.owner.id, playing: false });
  }
}
