import type { ModelPath } from '../assets/ModelPath';
import type { Entity } from '../scene/Entity';
import type { AnimationLayerWire } from '../runtime/AnimationWire';
import { createLayer } from '../runtime/internal';
import type { AnimationBus } from './AnimationBus';
import type { ClipName } from './ClipName';
import type { PlayOptions } from './PlayOptions';
import { prepareClip, type LoosePlayOptions } from './prepareClip';
import { nonnegativeF32 } from './validatePlay';

type ClipFile = [ModelPath, null][number];

/** @hidden The part of the Animator that a layer uses. */
export interface LayerHost {
  readonly owner: Entity;
  model(): string;
  targets(): readonly string[];
  readonly bus: AnimationBus;
  layerState(name: string): AnimationLayerWire;
  writeLayer(state: AnimationLayerWire): void;
}

/** A layer of an Animator. It plays its own clips on its bones and on all the bones below them. */
export class AnimatorLayer<M extends ModelPath = ModelPath> {
  readonly #name: string;

  readonly #host: LayerHost;

  private constructor(name: string, host: LayerHost) {
    this.#name = name;
    this.#host = host;
  }

  /** @hidden */
  static [createLayer](name: string, host: LayerHost): AnimatorLayer {
    return new AnimatorLayer(name, host);
  }

  get #state(): AnimationLayerWire {
    return this.#host.layerState(this.#name);
  }

  #checkLive(call: string): void {
    if (!this.#host.owner.isAlive) throw new Error(`${call} needs a live model entity.`);
  }

  /** Name of the layer. */
  get name(): string {
    return this.#name;
  }

  /** The bones of the layer. The layer also moves all the bones below them. */
  get bones(): readonly string[] {
    return this.#state.bones;
  }

  /** How much the layer replaces the pose below, from 0 to 1. */
  get weight(): number {
    return this.#state.weight;
  }

  set weight(value: number) {
    this.#checkLive('Animator.layer');
    if (typeof value !== 'number' || !(value >= 0 && value <= 1)) {
      throw new RangeError(
        `The layer ${this.#name} needs a weight from 0 to 1, such as 0.5. It got ${String(value)}.`,
      );
    }
    this.#host.bus.setAnimationLayer({
      id: this.#host.owner.id,
      layer: this.#name,
      bones: null,
      weight: value,
    });
    this.#host.writeLayer({ ...this.#state, weight: value });
  }

  /** Name of the active clip of the layer, or null. */
  get clip(): string | null {
    return this.#state.clip;
  }

  /** Path of the active clip file, or null. */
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

  /** Plays a clip from the model file on this layer. The first clip fades in by the crossfade. */
  play(clip: ClipName<M>, options?: PlayOptions): void;

  /** Plays a clip from a second loaded model file on this layer. */
  play<F extends ModelPath>(
    clip: NoInfer<ClipName<F>>,
    options: PlayOptions<F> & { from: F },
  ): void;

  play(clip: string, options: LoosePlayOptions = {}): void {
    this.#checkLive('Animator.play');
    const state = this.#state;
    const prepared = prepareClip(this.#host.model(), this.#host.targets(), state, clip, options);
    this.#host.bus.playAnimation({
      id: this.#host.owner.id,
      clip,
      from: prepared.from,
      crossfade: prepared.crossfade,
      speed: prepared.speed,
      loop: prepared.loop,
      time: prepared.time,
      layer: this.#name,
    });
    this.#host.writeLayer({ ...state, ...prepared.next });
  }

  /** Stops the clip of the layer. It fades out by the crossfade. The default is 0 (at once). */
  stop(options: { crossfade?: number } = {}): void {
    this.#checkLive('Animator.stop');
    const crossfade = options.crossfade === undefined ? 0 : options.crossfade;
    if (!nonnegativeF32(crossfade)) {
      throw new RangeError(
        `Animator.stop needs a crossfade of 0 seconds or more for the layer ${this.#name}, such as 0.15. It got ${crossfade}.`,
      );
    }
    this.#host.bus.stopAnimation({ id: this.#host.owner.id, layer: this.#name, crossfade });
    this.#host.writeLayer({
      ...this.#state,
      clip: null,
      from: null,
      time: 0,
      length: 0,
      speed: 1,
      loop: false,
      finished: false,
      clip_label: null,
    });
  }
}
