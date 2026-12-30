import type { ModelPath } from '../assets/ModelPath';
import { checkOptions } from '../runtime/checkOptions';
import { nearestField } from '../runtime/nearestField';
import type { ClothWire, RigPartWire, RigWire } from '../runtime/RigWire';
import { createClothPiece, createRig, physicsRigKey, updateRig } from '../runtime/internal';
import type { ClothName } from './ClothName';
import { ClothPiece } from './ClothPiece';
import type { PhysicsRigKey } from './PhysicsRigKey';
import type { RagdollState } from './RagdollState';
import type { StartRagdollOptions, StopRagdollOptions } from './RagdollOptions';
import type { RigHost } from './RigHost';

/**
 * The physics rig of a model: hit boxes on its bones, and its ragdoll. Get it with
 * `entity.get(PhysicsRig.of(model))` on the model entity.
 */
export class PhysicsRig<M extends ModelPath = ModelPath> {
  #state: RigWire;

  readonly #id: number;

  readonly #host: RigHost;

  private constructor(id: number, state: RigWire, host: RigHost) {
    this.#id = id;
    this.#state = state;
    this.#host = host;
    this.#showParts();
  }

  /** Gives the key of the rig of the model for `entity.get()`. */
  static of<M extends ModelPath>(model: M): PhysicsRigKey<M> {
    return Object.freeze({ [physicsRigKey]: true as const, model });
  }

  /** @hidden */
  static [createRig](id: number, state: RigWire, host: RigHost): PhysicsRig {
    return new PhysicsRig(id, state, host);
  }

  /** @hidden */
  [updateRig](state: RigWire): void {
    this.#state = state;
    this.#showParts();
  }

  /** Path of the model of this rig. */
  get model(): M {
    return this.#state.model as M;
  }

  /** The state at the start of this script phase. */
  get ragdoll(): RagdollState {
    return this.#state.state;
  }

  /**
   * `true` when the rig is limp or powered and each started part sleeps after a physics step as
   * a dynamic body. A part on a moving lift never sleeps, so a game that removes bodies also
   * needs a timer.
   */
  get settled(): boolean {
    return this.#state.settled;
  }

  /**
   * Makes the parts free of the clip at once, so an impulse in the same phase moves them. A second
   * start adds the parts that have not started and sets the strength on all started parts.
   */
  startRagdoll(options?: StartRagdollOptions<M>): void {
    checkOptions('PhysicsRig.startRagdoll', options, ['strength', 'from'], '{ strength: 0.5 }');
    const strength = options?.strength === undefined ? 0 : options.strength;
    if (!(typeof strength === 'number' && strength >= 0 && strength <= 1)) {
      throw new RangeError(
        `PhysicsRig.startRagdoll needs a strength from 0 to 1. It got ${String(strength)}.`,
      );
    }
    const from = options?.from;
    const { parts } = this.#state;
    const starts = from === undefined ? parts : this.#below(this.#partOn(from));
    for (const part of starts) {
      if (part.above !== null && !this.#host.hasJoint(part.id)) {
        throw new Error(
          `The part ${part.bone} has no joint, so this rig cannot start a ragdoll. ` +
            'Add a joint to its part in physics_rig.',
        );
      }
    }
    for (const part of starts) {
      part.started = true;
      part.kind = 'dynamic';
    }
    this.#showParts();
    this.#host.startRagdoll(this.#id, from ?? null, strength);
  }

  /** Blends the started parts back to the clip. A stop of a rig that is off changes nothing. */
  stopRagdoll(options?: StopRagdollOptions): void {
    checkOptions('PhysicsRig.stopRagdoll', options, ['blend'], '{ blend: 0.3 }');
    const blend = options?.blend === undefined ? 0.2 : options.blend;
    if (!(typeof blend === 'number' && Number.isFinite(blend) && blend >= 0)) {
      throw new RangeError(
        'PhysicsRig.stopRagdoll needs a finite blend time of 0 or more seconds. ' +
          `It got ${String(blend)}.`,
      );
    }
    const started = this.#state.parts.filter((part) => part.started);
    if (started.length === 0) return;
    for (const part of started) part.kind = 'kinematic';
    this.#showParts();
    this.#host.stopRagdoll(this.#id, blend);
  }

  /** Gives the piece of cloth with the name from the `cloth` list of the rig. */
  cloth(name: ClothName<M>): ClothPiece<M> {
    const piece = this.#pieceNamed(name);
    return ClothPiece[createClothPiece]<M>(name, {
      enabled: () =>
        this.#state.cloth?.find((found) => found.name === piece.name)?.enabled ?? false,
      send: (change) => this.#host.setCloth(this.#id, piece.name, change),
      layers: () => this.#host.collisionLayers,
    });
  }

  #pieceNamed(name: unknown): ClothWire {
    const { cloth, model } = this.#state;
    if (cloth === null) {
      throw new Error(
        'PhysicsRig.cloth needs the cloth plugin. Set cloth = true in [plugins] of phi.toml.',
      );
    }
    const piece = cloth.find((found) => found.name === name);
    if (piece) return piece;
    const names = cloth.map((found) => found.name);
    const near = typeof name === 'string' ? nearestField(name, names) : undefined;
    let hint = `It has ${names.join(', ')}.`;
    if (near) hint = `Did you mean ${near}?`;
    else if (names.length === 0) hint = 'Give its model placement a physics_rig with a cloth list.';
    throw new RangeError(`The rig of ${model} has no cloth ${String(name)}. ${hint}`);
  }

  #partOn(bone: unknown): RigPartWire {
    const { parts, model } = this.#state;
    const part = parts.find((found) => found.bone === bone);
    if (part) return part;
    const bones = parts.map((found) => found.bone).join(', ');
    throw new RangeError(`The rig of ${model} has no part on ${String(bone)}. It has ${bones}.`);
  }

  /** The part and all parts below it, in the order of the rig file. */
  #below(first: RigPartWire): RigPartWire[] {
    const { parts } = this.#state;
    const start = parts.indexOf(first);
    return parts.filter((_, part) => {
      let index: number | null = part;
      while (index !== null && index !== start) index = parts[index].above;
      return index === start;
    });
  }

  #showParts(): void {
    for (const part of this.#state.parts) this.#host.setPart(part.id, part.kind, part.started);
  }
}
