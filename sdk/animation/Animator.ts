import type { ModelPath } from '../assets/ModelPath';
import type { Entity } from '../scene/Entity';
import type { AnimationLayerWire, AnimatorWire } from '../runtime/AnimationWire';
import { assetBridge } from '../runtime/AssetBridge';
import {
  animatorKey,
  createAnimator,
  createLayer,
  declareLayers,
  layerBones,
  updateAnimator,
} from '../runtime/internal';
import type { EntityWorld } from '../runtime/EntityWorld';
import type { AnimationBus } from './AnimationBus';
import type { AnimatorKey } from './AnimatorKey';
import { AnimatorLayer } from './AnimatorLayer';
import type { ClipName } from './ClipName';
import type { LayerBones } from './LayerBones';
import type { LayerHost } from './LayerHost';
import type { LayerOptions } from './LayerOptions';
import type { MarkerEvent } from './MarkerEvent';
import type { MarkerName } from './MarkerName';
import type { PlayOptions } from './PlayOptions';
import { nearestField } from '../runtime/nearestField';
import { prepareClip, type LoosePlayOptions } from './prepareClip';
import { readLayers } from './readLayers';

type ClipFile = [ModelPath, null][number];

/** The runtime world that keeps the marker callbacks and knows the running component. */
type MarkerHost = Pick<EntityWorld, 'caller' | 'markers'>;

function markerHint(name: string, markers: readonly string[]): string {
  const near = nearestField(name, markers);
  if (near !== undefined) return `Did you mean '${near}'?`;
  return markers.length === 0 ? 'It has no markers.' : `It has ${markers.join(', ')}.`;
}

function sameBones(a: readonly string[], b: readonly string[]): boolean {
  return a.length === b.length && a.every((bone, index) => bone === b[index]);
}

export class Animator<M extends ModelPath = ModelPath, L extends string = never> {
  #state: AnimatorWire;

  #targets: readonly string[];

  #markers: readonly string[];

  /** The declared bones of each layer, in the order of the declarations. */
  readonly #declared = new Map<string, readonly string[]>();

  readonly #layers = new Map<string, AnimatorLayer<M>>();

  readonly #host: LayerHost;

  private constructor(
    private readonly owner: Entity,
    state: AnimatorWire,
    private readonly bus: AnimationBus,
    private readonly markerHost: MarkerHost,
  ) {
    this.#state = state;
    this.#targets = state.targets ?? [];
    this.#markers = state.markers ?? [];
    this.#host = {
      owner,
      bus,
      model: () => this.#state.model,
      targets: () => this.#targets,
      layerState: (name) => this.#layerState(name),
      writeLayer: (layer) => this.#writeLayer(layer),
    };
  }

  /** Gives the typed animator key for the model path, with the layers of the model. */
  static of<M extends ModelPath, L extends string = never>(
    model: M,
    options?: LayerOptions<M, L>,
  ): AnimatorKey<M, L> {
    const layers = readLayers(options) as Readonly<Record<L, readonly string[]>>;
    return Object.freeze({ [animatorKey]: true as const, model, [layerBones]: layers });
  }

  /** @hidden */
  static [createAnimator](
    owner: Entity,
    state: AnimatorWire,
    bus: AnimationBus,
    markerHost: MarkerHost,
  ): Animator {
    return new Animator(owner, state, bus, markerHost);
  }

  /** @hidden */
  [updateAnimator](state: AnimatorWire): void {
    this.#state = state;
    if (state.targets) this.#targets = state.targets;
    if (state.markers) this.#markers = state.markers;
  }

  /** @hidden Two declarations of one layer must give the same bones. */
  [declareLayers](layers: LayerBones): void {
    for (const [name, bones] of Object.entries(layers)) {
      const known = this.#declared.get(name);
      if (known && !sameBones(known, bones)) {
        throw new Error(
          `The layer ${name} already has the bones ${known.join(', ')}. It got ${bones.join(', ')}.`,
        );
      }
    }
    for (const [name, bones] of Object.entries(layers)) {
      if (!this.#declared.has(name)) this.#declared.set(name, bones);
    }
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

  /**
   * Gives a declared layer. The engine gets the declared layers up to this one, in the order of
   * the declarations, so the last declared layer is on top.
   */
  layer(name: L): AnimatorLayer<M> {
    if (!this.owner.isAlive) throw new Error('Animator.layer needs a live model entity.');
    if (!this.#declared.has(name)) {
      const names = [...this.#declared.keys()];
      const available = names.length === 0 ? 'It has no layers.' : `It has ${names.join(', ')}.`;
      throw new Error(`The Animator has no layer ${String(name)}. ${available}`);
    }
    for (const [declared, bones] of this.#declared) {
      this.#sendLayer(declared, bones);
      if (declared === name) break;
    }
    let layer = this.#layers.get(name);
    if (!layer) {
      layer = AnimatorLayer[createLayer](name, this.#host);
      this.#layers.set(name, layer);
    }
    return layer;
  }

  #sendLayer(name: string, bones: readonly string[]): void {
    const current = this.#state.layers?.find((layer) => layer.name === name);
    if (current && sameBones(current.bones, bones)) return;
    const { model } = this.#state;
    const source = assetBridge.animationModel(model);
    if (!source) {
      throw new Error(
        `Animator.layer needs ${model} to be loaded first. Call Assets.preload(['${model}']).`,
      );
    }
    const missing = bones.find((bone) => !source.bones.includes(bone));
    if (missing !== undefined) {
      throw new Error(`The layer ${name} found no bone ${missing} in ${model}.`);
    }
    this.bus.setAnimationLayer({ id: this.owner.id, layer: name, bones, weight: null });
    this.#writeLayer(
      current
        ? { ...current, bones }
        : {
            name,
            bones,
            weight: 1,
            clip: null,
            from: null,
            time: 0,
            length: 0,
            speed: 1,
            loop: false,
            finished: false,
            clip_label: null,
          },
    );
  }

  #layerState(name: string): AnimationLayerWire {
    const layer = this.#state.layers?.find((entry) => entry.name === name);
    if (!layer) throw new Error(`The Animator has no layer ${name}. Call layer('${name}') again.`);
    return layer;
  }

  #writeLayer(state: AnimationLayerWire): void {
    const layers = this.#state.layers ?? [];
    const known = layers.some((layer) => layer.name === state.name);
    this.#state = {
      ...this.#state,
      layers: known
        ? layers.map((layer) => (layer.name === state.name ? state : layer))
        : [...layers, state],
    };
  }

  /**
   * Calls the callback each time the clock of a playing main clip passes the marker. The calling
   * component owns the callback, and a new call of the same component and name replaces it.
   */
  onMarker<N extends MarkerName<M>>(
    name: N,
    callback: (marker: MarkerEvent<M, N, L>) => void,
  ): void {
    if (name === '') throw new Error("Animator.onMarker needs a marker name, such as 'contact'.");
    if (!this.owner.isAlive) throw new Error('Animator.onMarker needs a live model entity.');
    if (!this.#markers.includes(name)) {
      throw new Error(
        `The Animator of ${this.#state.model} has no marker '${name}'. ${markerHint(name, this.#markers)}`,
      );
    }
    const owner = this.markerHost.caller;
    if (!owner) {
      throw new Error('Animator.onMarker needs a component. Call it in onStart() of a component.');
    }
    // The name check above gives the event the marker names of the game. The type gives only
    // the layers of this key. A layer from animation.set_layer or another Animator.of key also
    // arrives, with a name that is not in L.
    this.markerHost.markers.add(this.owner, name, owner, (marker) =>
      callback(marker as MarkerEvent<M, N, L>),
    );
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
      layer: null,
    });
    this.#state = { ...this.#state, ...prepared.next };
  }
}
