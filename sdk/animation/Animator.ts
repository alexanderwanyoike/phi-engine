import type { ModelPath } from '../assets/ModelPath';
import type { Entity } from '../scene/Entity';
import type { AnimatorWire } from '../runtime/AnimationWire';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import { assetBridge } from '../runtime/AssetBridge';
import { animatorKey, createAnimator, updateAnimator } from '../runtime/internal';
import type { AnimatorKey } from './AnimatorKey';
import type { ClipName } from './ClipName';
import type { PlayOptions } from './PlayOptions';
import { checkAnimationNumber, checkAnimationTime, checkBinding } from './validatePlay';

type ClipFile = [ModelPath, null][number];

function sourceError(file: string): Error | undefined {
  const status = assetBridge.assetState(file);
  if (status?.state === 'loading') {
    return new Error(
      `Animator.play cannot find a ready clip while ${file} loads. Wait for the load to finish.`,
    );
  }
  if (status?.state === 'failed') {
    return new Error(`Animator.play cannot use ${file}. ${status.error}`);
  }
  return undefined;
}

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

  get model(): M {
    return this.#state.model as M;
  }

  get clip(): string | null {
    return this.#state.clip;
  }

  get clipFile(): ClipFile {
    return this.#state.from as ClipFile;
  }

  get time(): number {
    return this.#state.time;
  }

  get length(): number {
    return this.#state.length;
  }

  get speed(): number {
    return this.#state.speed;
  }

  get loop(): boolean {
    return this.#state.loop;
  }

  get finished(): boolean {
    return this.#state.finished;
  }

  play(clip: ClipName<M>, options?: PlayOptions): void;

  play<F extends ModelPath>(
    clip: NoInfer<ClipName<F>>,
    options: PlayOptions<F> & { from: F },
  ): void;

  play(clip: string, options: Omit<PlayOptions, 'from'> & { from?: string } = {}): void {
    if (!this.owner.isAlive) throw new Error('Animator.play needs a live model entity.');
    const crossfade = options.crossfade === undefined ? 0 : options.crossfade;
    const speed = options.speed === undefined ? 1 : options.speed;
    const loop = options.loop === undefined ? false : options.loop;
    checkAnimationNumber(crossfade, 'crossfade');
    checkAnimationNumber(speed, 'speed');
    if (typeof loop !== 'boolean') {
      throw new TypeError(
        `Animator.play needs a boolean loop flag, such as true. It got ${String(loop)}.`,
      );
    }
    const { from } = options;
    if (from !== undefined && typeof from !== 'string') {
      throw new TypeError(
        `Animator.play needs a model path for from, such as '${this.#state.model}'. It got ${String(from)}.`,
      );
    }
    const file = from ?? this.#state.model;
    const source = assetBridge.animationModel(file);
    if (!source) {
      throw (
        sourceError(file) ??
        new Error(
          `Animator.play needs ${file} to be loaded first. Call Assets.preload(['${file}']).`,
        )
      );
    }
    const selected = source.clips.find((entry) => entry.name === clip);
    if (!selected) {
      const available = source.clips.map((entry) => entry.name).join(', ');
      const hint =
        source.clips.length === 0
          ? "The file has no clips. Load a clip file and use from, such as { from: 'assets/models/moves.glb' }."
          : `It has ${available}.`;
      throw (
        sourceError(file) ?? new Error(`Animator.play found no clip ${clip} in ${file}. ${hint}`)
      );
    }
    if (options.time !== undefined) checkAnimationTime(options.time, selected.length, clip);
    checkBinding(this.#targets, selected.tracks, clip, file, this.#state.model);
    const repeated = this.#state.clip === clip && this.#state.clip_label === selected.label;
    const finished = !this.loop && this.time >= selected.length;
    const time = Math.min(options.time ?? (repeated && !finished ? this.time : 0), selected.length);
    this.bus.playAnimation({
      id: this.owner.id,
      clip,
      from: from ?? null,
      crossfade,
      speed,
      loop,
      time: options.time ?? null,
    });
    this.#state = {
      model: this.#state.model,
      clip,
      from: file,
      time,
      length: selected.length,
      speed,
      loop,
      finished: !loop && time >= selected.length,
      clip_label: selected.label,
    };
  }
}
