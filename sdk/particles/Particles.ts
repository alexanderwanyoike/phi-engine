import type { EffectPath } from '../assets/EffectPath';
import { Color } from '../math/Color';
import type { ParticlesWire } from '../runtime/ParticlesWire';
import { describeOption } from '../runtime/describeOption';
import { nearestField } from '../runtime/nearestField';
import { createEmitter, createParticles, particlesKey, updateParticles } from '../runtime/internal';
import type { Entity } from '../scene/Entity';
import type { EmitterHost } from './EmitterHost';
import type { EmitterName } from './EmitterName';
import { ParticleEmitter } from './ParticleEmitter';
import { colorValue } from './particleValues';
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
    if (typeof effect !== 'string') {
      throw new TypeError(
        `Particles.of needs an effect path, such as 'assets/effects/hit-burst.vfx'. It got ${describeOption(effect)}.`,
      );
    }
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

  /** Path of the effect file, or null for an effect that the engine did not load from a file. */
  get effect(): E | null {
    return this.#state.effect as E | null;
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
    this.bus.setParticles({
      id: this.owner.id,
      tint: colorValue('Particles.tint', value, 'color'),
    });
  }

  /**
   * The load error of the effect file, or else of the first image of the effect, in path order,
   * that did not load, or else the first emitter patch of this entity that the effect refused,
   * such as an emitter name that the effect does not have, or null. After a failed reload, the
   * effect plays with the last good file until a save fixes the file. A load error clears when a
   * save fixes the file or the image. Rust checks the patches at each step. For an unknown emitter
   * name, only `reset()` of the particles clears it, because `emitter(name)` refuses the name. For
   * a refused value of a known emitter, `reset()` of the particles or of the emitter clears it,
   * and so does a `set(patch)` that makes the values valid.
   */
  get error(): string | null {
    return this.#state.error;
  }

  /** Gives the emitter with the name from the effect file. */
  emitter(name: EmitterName<E>): ParticleEmitter {
    const names = this.#state.emitters.map((status) => status.name);
    // Before the effect loads, the names are not known, and Rust checks the name.
    if (names.length > 0 && !names.includes(String(name))) {
      const nearest = nearestField(String(name), names);
      const hint = nearest ? `Did you mean '${nearest}'?` : `It has ${names.join(', ')}.`;
      throw new Error(
        `Particles of ${this.#state.effect} has no emitter '${String(name)}'. ${hint}`,
      );
    }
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

  /**
   * Removes the emitter values of this entity, also for emitter names that the effect does not
   * have. Each emitter has the values of the effect file again. The live particles stay.
   */
  reset(): void {
    this.bus.setParticles({ id: this.owner.id, reset: true });
  }
}
