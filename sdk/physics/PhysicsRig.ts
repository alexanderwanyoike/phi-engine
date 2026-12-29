import type { ModelPath } from '../assets/ModelPath';
import type { RigWire } from '../runtime/RigWire';
import { createRig, updateRig } from '../runtime/internal';
import type { RagdollState } from './RagdollState';
import type { RigHost } from './RigHost';

/** The physics rig of a model: hit boxes on its bones, and its ragdoll. */
export class PhysicsRig<M extends ModelPath = ModelPath> {
  #state: RigWire;

  readonly #host: RigHost;

  private constructor(state: RigWire, host: RigHost) {
    this.#state = state;
    this.#host = host;
    this.#showParts();
  }

  /** @hidden */
  static [createRig](state: RigWire, host: RigHost): PhysicsRig {
    return new PhysicsRig(state, host);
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

  #showParts(): void {
    for (const part of this.#state.parts) this.#host.setPart(part.id, part.kind, part.started);
  }
}
