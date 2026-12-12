import type { ModelPath } from '../assets/ModelPath';
import type { Entity } from '../scene/Entity';
import type { AnimatorWire } from '../runtime/AnimationWire';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import { animatorKey, createAnimator, updateAnimator } from '../runtime/internal';
import type { AnimatorKey } from './AnimatorKey';
import type { ClipName } from './ClipName';
import type { PlayOptions } from './PlayOptions';
import { prepareClip, type LoosePlayOptions } from './prepareClip';

type ClipFile = [ModelPath, null][number];

export class Animator<M extends ModelPath = ModelPath> {
  #state: AnimatorWire;

  #targets: readonly string[];

  private constructor(
    private readonly owner: Entity,
    state: AnimatorWire,
    private readonly bus: Pick<EngineOutputBus, 'playAnimation'>,
  ) {
    this.#state = state;
    this.#targets = state.targets ?? [];
  }

  /** Gives the typed animator key for the model path. */
  static of<M extends ModelPath>(model: M): AnimatorKey<M> {
    return Object.freeze({ [animatorKey]: true as const, model });
  }

  /** @hidden */
  static [createAnimator](
    owner: Entity,
    state: AnimatorWire,
    bus: Pick<EngineOutputBus, 'playAnimation'>,
  ): Animator {
    return new Animator(owner, state, bus);
  }

  /** @hidden */
  [updateAnimator](state: AnimatorWire): void {
    this.#state = state;
    if (state.targets) this.#targets = state.targets;
  }

  /** Path of the model that owns this animator. */
  get model(): M {
    return this.#state.model as M;
  }

  /** Name of the active clip, or null before play. */
  get clip(): string | null {
    return this.#state.clip;
  }

  /** Path of the active clip file, or null before play. */
  get clipFile(): ClipFile {
    return this.#state.from as ClipFile;
  }

  /** Current clip time in seconds, without render interpolation. */
  get time(): number {
    return this.#state.time;
  }

  /** Length of the active clip in seconds. */
  get length(): number {
    return this.#state.length;
  }

  /** Current time multiplier. Speed 0 holds the pose. */
  get speed(): number {
    return this.#state.speed;
  }

  /** True if the active clip repeats. */
  get loop(): boolean {
    return this.#state.loop;
  }

  /** True if a clip that does not loop has ended. */
  get finished(): boolean {
    return this.#state.finished;
  }

  /** Plays a clip from the model file and applies the options. */
  play(clip: ClipName<M>, options?: PlayOptions): void;

  /** Plays a clip from a second loaded model file on this animator. */
  play<F extends ModelPath>(
    clip: NoInfer<ClipName<F>>,
    options: PlayOptions<F> & { from: F },
  ): void;

  play(clip: string, options: LoosePlayOptions = {}): void {
    if (!this.owner.isAlive) throw new Error('Animator.play needs a live model entity.');
    const prepared = prepareClip(this.#state.model, this.#targets, this.#state, clip, options);
    this.bus.playAnimation({
      id: this.owner.id,
      clip,
      from: prepared.from,
      crossfade: prepared.crossfade,
      speed: prepared.speed,
      loop: prepared.loop,
      time: prepared.time,
    });
    this.#state = { model: this.#state.model, ...prepared.next };
  }
}
